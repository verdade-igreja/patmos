//! The link between a run order and the Emet service it was made from.

use rusqlite::params;

use crate::error::sqlite;
use crate::{EventId, Library, LibraryError, SongId};

/// A run order made from an Emet service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmetRun {
    /// The id Emet gave the service.
    pub service: String,
    pub event: EventId,
    /// The service's songs that were in the run order, or had been, when it was last brought
    /// in. One the operator took out since is not added again.
    pub songs: Vec<SongId>,
}

impl Library {
    /// Remembers that `run` came from its service, replacing what was held for that run order.
    pub fn link_emet_run(&mut self, run: &EmetRun) -> Result<(), LibraryError> {
        let songs: Vec<String> = run.songs.iter().map(|song| song.0.to_string()).collect();
        self.conn
            .execute(
                "INSERT INTO emet_runs (event_id, service_id, songs) VALUES (?1, ?2, ?3)
                 ON CONFLICT (event_id) DO UPDATE SET service_id = ?2, songs = ?3",
                params![run.event.0, run.service, songs.join(",")],
            )
            .map_err(sqlite)?;
        Ok(())
    }

    /// Every link to a run order that is not deleted, newest run order first.
    pub fn emet_runs(&self) -> Result<Vec<EmetRun>, LibraryError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT r.service_id, r.event_id, r.songs FROM emet_runs r
                 JOIN events e ON e.id = r.event_id
                 WHERE e.deleted = 0 ORDER BY r.event_id DESC",
            )
            .map_err(sqlite)?;
        stmt.query_map([], |row| {
            Ok(EmetRun {
                service: row.get(0)?,
                event: EventId(row.get(1)?),
                songs: row
                    .get::<_, String>(2)?
                    .split(',')
                    .filter_map(|id| id.parse().ok().map(SongId))
                    .collect(),
            })
        })
        .map_err(sqlite)?
        .collect::<Result<_, _>>()
        .map_err(sqlite)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MIGRATIONS, apply_migration, configure};

    fn link(service: &str, event: EventId, songs: &[i64]) -> EmetRun {
        EmetRun {
            service: service.to_owned(),
            event,
            songs: songs.iter().copied().map(SongId).collect(),
        }
    }

    #[test]
    fn a_link_is_replaced_and_leaves_with_its_run_order() {
        let mut library = Library::open_in_memory().expect("library");
        let run = library
            .create_event("2026-12-20", "Domingo")
            .expect("event");
        library
            .link_emet_run(&link("a", run, &[1, 2]))
            .expect("link");
        library.link_emet_run(&link("a", run, &[2])).expect("again");
        assert_eq!(library.emet_runs().expect("links"), [link("a", run, &[2])]);
        library.delete_event(run).expect("delete");
        assert!(library.emet_runs().expect("links").is_empty());
        library.undelete_event(run).expect("undo");
        assert_eq!(library.emet_runs().expect("links").len(), 1);
    }

    #[test]
    fn the_migration_adds_the_links_to_a_library_of_the_previous_schema() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("patmos.db");
        let previous = MIGRATIONS.len() - 1;
        {
            let mut conn = rusqlite::Connection::open(&path).expect("db");
            configure(&conn).expect("configure");
            for (offset, migration) in MIGRATIONS[..previous].iter().enumerate() {
                apply_migration(&mut conn, migration, offset as i64 + 1).expect("migration");
            }
            conn.execute(
                "INSERT INTO events (date, name) VALUES ('2026-12-20', 'Domingo')",
                [],
            )
            .expect("event");
        }
        let mut library = Library::open(&path).expect("library");
        let events = library.events().expect("events");
        assert_eq!(events.len(), 1);
        assert!(library.emet_runs().expect("links").is_empty());
        library
            .link_emet_run(&link("a", events[0].id, &[]))
            .expect("link");
        drop(library);
        let library = Library::open(&path).expect("reopen");
        assert_eq!(library.emet_runs().expect("links").len(), 1);
    }
}
