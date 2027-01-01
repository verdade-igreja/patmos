# 06 Damaged data still opens

Status: open
Blocked by: none

## What

Try, on a copy of a library: a damaged or half-written database; a database from a newer Patmos; a missing or truncated media file; a full disk during save and during import; a folder that cannot be written.

The library code sets no `journal_mode` and runs no `integrity_check`: decide whether it should, and whether a copy is kept before a schema change.

## Done when

- Each case has a test: Patmos opens, or says in plain words what is wrong and what to do (15-ux/26), and no good data is lost.
