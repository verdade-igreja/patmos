# 05 The announcement row loses its button

Status: done
Blocked by: 04
Design: ../reference/run-order-states-pt-br-1080.png (Avisos in columns 1–3), ../notes.md#announcements

## What

- Remove `publish_button`, `RUN_PUBLISH_W` and the shift of the row controls for announcements
  in `crates/patmos/src/app/view/run_order.rs`. An announcement row is laid out like any item.
- A click selects it, as today. Check that the centre then opens it with its Publicar and Parar
  (`ViewerIntent::PublishAnnouncement` / `StopAnnouncement` in `view/viewer.rs`). If a single
  click does not open it in the centre today, make it do so; this is the only way left to
  publish from the run order.
- A double click still opens the announcements sheet on it (`run_column.rs`).
- On air, the row is live (ticket 01 already paints it amber).
- Drop `Intent::PublishAnnouncement` and `Intent::StopAnnouncement` from the run order's
  `Intent` if nothing else pushes them, and their handling in `run_column.rs`. F6 is unchanged.

## Done when

- Behaviour: a test that a click on an announcement row pushes `Select` and nothing that
  touches the output; an app-level test that selecting it lets the centre publish it.
- Look: `scripts/view-screenshots.sh run-order-built`; the Avisos rows in columns 1–3 match. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

- A single click already opened the announcement in the centre with its Publicar and Parar
  (`viewer_data` gives `Content::Announcement` for the selected row): no change needed there.
- `publish_button`, `RUN_PUBLISH_W`, and the run order's `PublishAnnouncement` /
  `StopAnnouncement` (and their handling in `run_column.rs`) are gone. The centre keeps its own
  intents of the same names. The i18n keys stay: the centre uses them.
- Tests: a click anywhere on an announcement row, on air or not, pushes only `Select`; the app
  test `a_selected_row_publishes_and_stops_from_the_centre` selects the row, reads the centre
  (`ViewerData::announcement`, test only) and publishes and stops it from there.
- Look check, columns 1–3 (both frames, both languages): the Avisos rows match. Differences:
  the checklist bar's colours (ticket 06).

