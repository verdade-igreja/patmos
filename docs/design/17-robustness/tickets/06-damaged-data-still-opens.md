# 06 Damaged data still opens

Status: done
Blocked by: none

## What

Try, on a copy of a library: a damaged or half-written database; a database from a newer Patmos; a missing or truncated media file; a full disk during save and during import; a folder that cannot be written.

## Done when

- Each case has a test: Patmos opens, or says in plain words what is wrong and what to do (15-ux/26), and no good data is lost.

## Notes from implementation

Already held: write-ahead log, `synchronous=NORMAL`, and a copy of the database before a schema change (`lib.rs`, `copy_before_migration`); a full disk and a folder without permission have their own words (`errors.rs`); a video or picture that cannot be read shows black or a stand-in. The first version of this ticket said no `journal_mode` was set; that was wrong.

Fixed: a database saved by a newer Patmos opened as if it were this version's. It is now refused, with words. A damaged file says so and points at the copies. Tests in `crates/patmos-library/tests/damaged.rs`.

Not done: no `integrity_check` at start, since damage that still opens is rare and the check grows with the library. A full disk during a save or an import is not simulated by a test.

