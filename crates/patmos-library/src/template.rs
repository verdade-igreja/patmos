//! Named looks stored in the `templates` table.
//!
//! `data` is `patmos_core::template::write` text. The `name` column is that template's name, so
//! uniqueness and [`Library::templates`] order use the column. Migration v3 inserts
//! [`patmos_core::Template::standard`] with `builtin = 1`. That row can be edited and renamed.
//! [`Library::delete_template`] refuses it.

use patmos_core::Template;
use rusqlite::{OptionalExtension, params};

use crate::LibraryError;
use crate::error::sqlite;

use super::Library;

/// Row id of a template.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TemplateId(pub i64);

impl Library {
    /// Every template. The one named as [`Template::standard`] ("Padrão") comes first, even when
    /// that row is not the built-in. The rest follow by name, in Rust's string order (SQLite's
    /// binary order of the text).
    pub fn templates(&self) -> Result<Vec<(TemplateId, Template)>, LibraryError> {
        let padrao = Template::standard().name;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, data FROM templates
                 ORDER BY CASE WHEN name = ?1 THEN 0 ELSE 1 END, name",
            )
            .map_err(sqlite)?;
        let rows = stmt
            .query_map([padrao.as_str()], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(sqlite)?;
        let mut templates = Vec::new();
        for row in rows {
            let (id, data) = row.map_err(sqlite)?;
            let template =
                patmos_core::template::parse(&data).map_err(LibraryError::InvalidTemplate)?;
            templates.push((TemplateId(id), template));
        }
        Ok(templates)
    }

    /// Stores `template` with `builtin = 0`. The name must not already be stored.
    ///
    /// An invalid template is [`LibraryError::InvalidTemplate`]. A name already stored is
    /// [`LibraryError::Duplicate`].
    pub fn add_template(&mut self, template: &Template) -> Result<TemplateId, LibraryError> {
        template.validate().map_err(LibraryError::InvalidTemplate)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        if template_named(&tx, &template.name)?.is_some() {
            return Err(LibraryError::Duplicate(template.name.clone()));
        }
        tx.execute(
            "INSERT INTO templates (name, data, builtin) VALUES (?1, ?2, 0)",
            params![template.name, patmos_core::template::write(template)],
        )
        .map_err(sqlite)?;
        let id = TemplateId(tx.last_insert_rowid());
        tx.commit().map_err(sqlite)?;
        Ok(id)
    }

    /// Replaces the stored look. The built-in row stays built-in, including when its name changes.
    ///
    /// A missing id is [`LibraryError::NotFound`]. An invalid template is
    /// [`LibraryError::InvalidTemplate`]. Another row's name is [`LibraryError::Duplicate`].
    /// Keeping this row's own name is not a clash.
    pub fn update_template(
        &mut self,
        id: TemplateId,
        template: &Template,
    ) -> Result<(), LibraryError> {
        template.validate().map_err(LibraryError::InvalidTemplate)?;
        let tx = self.conn.transaction().map_err(sqlite)?;
        require_template(&tx, id)?;
        if let Some(owner) = template_named(&tx, &template.name)?
            && owner != id.0
        {
            return Err(LibraryError::Duplicate(template.name.clone()));
        }
        let changed = tx
            .execute(
                "UPDATE templates SET name = ?1, data = ?2 WHERE id = ?3",
                params![template.name, patmos_core::template::write(template), id.0],
            )
            .map_err(sqlite)?;
        super::ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Deletes the template. Event, song and item assignments that pointed at it become none
    /// (`ON DELETE SET NULL`).
    ///
    /// The built-in row is [`LibraryError::Protected`]. A missing id is [`LibraryError::NotFound`].
    pub fn delete_template(&mut self, id: TemplateId) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        let builtin: i64 = tx
            .query_row(
                "SELECT builtin FROM templates WHERE id = ?1",
                [id.0],
                |row| row.get(0),
            )
            .map_err(super::row_err)?;
        if builtin != 0 {
            return Err(LibraryError::Protected);
        }
        let changed = tx
            .execute("DELETE FROM templates WHERE id = ?1", [id.0])
            .map_err(sqlite)?;
        super::ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    /// Sets the event's template. `None` clears it.
    ///
    /// A missing event or template id is [`LibraryError::NotFound`].
    pub fn set_event_template(
        &mut self,
        event: super::EventId,
        template: Option<TemplateId>,
    ) -> Result<(), LibraryError> {
        self.assign_template(
            |conn| super::require_event(conn, event),
            "UPDATE events SET template_id = ?1 WHERE id = ?2",
            event.0,
            template,
        )
    }

    /// Sets the item's template. `None` clears it.
    ///
    /// A video or deck item is [`LibraryError::NotSong`]. A missing item or template id is
    /// [`LibraryError::NotFound`].
    pub fn set_item_template(
        &mut self,
        item: super::ItemId,
        template: Option<TemplateId>,
    ) -> Result<(), LibraryError> {
        self.assign_template(
            |conn| {
                super::item_song(conn, item)?;
                Ok(())
            },
            "UPDATE items SET template_id = ?1 WHERE id = ?2",
            item.0,
            template,
        )
    }

    /// Sets the song's default text model. `None` clears it.
    ///
    /// A missing song or template id is [`LibraryError::NotFound`].
    pub fn set_song_template(
        &mut self,
        song: super::SongId,
        template: Option<TemplateId>,
    ) -> Result<(), LibraryError> {
        self.assign_template(
            |conn| super::require_song(conn, song),
            "UPDATE songs SET template_id = ?1 WHERE id = ?2",
            song.0,
            template,
        )
    }

    /// The song's default text model, or `None` when it has none.
    ///
    /// A missing song is [`LibraryError::NotFound`].
    pub fn song_template(&self, song: super::SongId) -> Result<Option<TemplateId>, LibraryError> {
        self.template_of("SELECT template_id FROM songs WHERE id = ?1", song.0)
    }

    /// The event's template, or `None` when it has none.
    ///
    /// A missing event is [`LibraryError::NotFound`].
    pub fn event_template(
        &self,
        event: super::EventId,
    ) -> Result<Option<TemplateId>, LibraryError> {
        self.template_of("SELECT template_id FROM events WHERE id = ?1", event.0)
    }

    /// The item's template, or `None` when it has none.
    ///
    /// A video or deck item is [`LibraryError::NotSong`]. A missing item is
    /// [`LibraryError::NotFound`].
    pub fn item_template(&self, item: super::ItemId) -> Result<Option<TemplateId>, LibraryError> {
        super::item_song(&self.conn, item)?;
        self.template_of("SELECT template_id FROM items WHERE id = ?1", item.0)
    }

    /// How many songs have `id` as their default text model ("usado por 3 músicas").
    pub fn template_song_count(&self, id: TemplateId) -> Result<usize, LibraryError> {
        let count: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(*) FROM songs WHERE template_id = ?1",
                [id.0],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        Ok(usize::try_from(count).unwrap_or(0))
    }

    /// Whether `id` is the built-in row.
    ///
    /// That row can be edited and renamed. [`Library::delete_template`] still refuses it.
    /// [`Library::templates`] does not carry the flag, and the row may no longer be named
    /// "Padrão", so the editor asks here before offering delete. A missing id is
    /// [`LibraryError::NotFound`].
    pub fn template_is_builtin(&self, id: TemplateId) -> Result<bool, LibraryError> {
        let builtin: Option<i64> = self
            .conn
            .query_row(
                "SELECT builtin FROM templates WHERE id = ?1",
                [id.0],
                |row| row.get(0),
            )
            .optional()
            .map_err(sqlite)?;
        match builtin {
            Some(flag) => Ok(flag != 0),
            None => Err(LibraryError::NotFound),
        }
    }

    fn assign_template(
        &mut self,
        owner_exists: impl FnOnce(&rusqlite::Connection) -> Result<(), LibraryError>,
        update: &str,
        owner: i64,
        template: Option<TemplateId>,
    ) -> Result<(), LibraryError> {
        let tx = self.conn.transaction().map_err(sqlite)?;
        owner_exists(&tx)?;
        if let Some(id) = template {
            require_template(&tx, id)?;
        }
        let changed = tx
            .execute(update, params![template.map(|id| id.0), owner])
            .map_err(sqlite)?;
        super::ensure_changed(changed)?;
        tx.commit().map_err(sqlite)?;
        Ok(())
    }

    fn template_of(&self, sql: &str, id: i64) -> Result<Option<TemplateId>, LibraryError> {
        self.conn
            .query_row(sql, [id], |row| row.get::<_, Option<i64>>(0))
            .map(|value| value.map(TemplateId))
            .map_err(super::row_err)
    }
}

/// Inserts [`Template::standard`] as the built-in row. Migration v3 calls this once.
pub(crate) fn insert_standard(conn: &rusqlite::Connection) -> Result<(), LibraryError> {
    let template = Template::standard();
    template.validate().map_err(LibraryError::InvalidTemplate)?;
    conn.execute(
        "INSERT INTO templates (name, data, builtin) VALUES (?1, ?2, 1)",
        params![template.name, patmos_core::template::write(&template)],
    )
    .map_err(sqlite)?;
    Ok(())
}

fn template_named(conn: &rusqlite::Connection, name: &str) -> Result<Option<i64>, LibraryError> {
    conn.query_row("SELECT id FROM templates WHERE name = ?1", [name], |row| {
        row.get(0)
    })
    .optional()
    .map_err(sqlite)
}

fn require_template(conn: &rusqlite::Connection, id: TemplateId) -> Result<(), LibraryError> {
    let found: Option<i64> = conn
        .query_row("SELECT id FROM templates WHERE id = ?1", [id.0], |row| {
            row.get(0)
        })
        .optional()
        .map_err(sqlite)?;
    found.map(|_| ()).ok_or(LibraryError::NotFound)
}
