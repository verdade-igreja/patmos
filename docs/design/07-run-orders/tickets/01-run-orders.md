# 01 Roteiros: one page to open, copy and make run orders

Status: done
Blocked by: none
Design: ../reference/run-orders-*-<lang>-1080.png, ../notes.md

## What

- `patmos-library`: `events.time`, `set_event_time`, `create_event_on_run_template` (a chosen
  day, time and name).
- `view/run_setup/orders.rs`: the list, the start cards, Dia, Horário, Nome and the foot.
- `app/run_setup.rs`: `RunSetup` holds only what the operator chose; `resolve` works out the
  rest (time, day and name from the start). `create_run` makes it.
- Menu: two Roteiro entries.

## Done when

- Tests: controls stay inside the page in both languages and three sizes; no rect moves with
  the start, the time or the question; clicks become intents; Create and Enter wait for
  ready; a question answers alone; `resolve` and `split_runs` unit tests; the library keeps
  the day, time and name.
- Look: compared with `wire-run-orders`.
- `scripts/check.sh` passes.

## Notes from implementation

- Compared with the wireframe: same places. The differences are on purpose and listed in
  notes.md: the Dia stepper, the copy card, the hint.
- Fluent compares a numeric variant key with a string argument as a number. The month is
  passed as `m12` so `[m12] dez` matches.
- The unused "event menu" label (`event_menu_label`, `event-menu-item`) was removed.
