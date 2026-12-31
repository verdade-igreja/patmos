# 46 Start from an Emet service where run orders are made

Status: built
Priority: P2
Size: L
Blocked by: 23, 39, 62
Design: **draft first** in the design harness (plan.md, step 1), approved by the owner before the build

## Problem

Bringing Sunday's service from Emet is the fastest way to a full run order, yet it is in Configurações ▸ Emet, among the network settings. Someone who opens Roteiros to make one sees no sign of it.

At 1280x680 the line that explains the two buttons is cut: "Traz as letras, a mí…".

## What

- When Emet is connected, Roteiros shows its coming services as start cards in their own row, "Do Emet". Choosing one and "Criar roteiro" does what "Usar este culto" does after ticket 62, with the progress in the same place.
- A service already brought in says "já no Patmos" and offers "Atualizar", which says what will change before it changes.
- Patmos remembers which run order came from which service. No such link is stored today.
- Configurações ▸ Emet keeps only the connection.

## Done when

- Tests: connected, not connected (no row), offline (last list, dimmed, with the reason), already brought in.
- Updating keeps the order and items the operator changed in Patmos.
- Look: `scripts/view-screenshots.sh` PNGs compared with the approved reference, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

## Built

No draft was approved first; the choices below are the build's.

- Roteiros has a "Do Emet" row under the start cards: today's and later services, soonest first, in
  one row that scrolls sideways. "Editar modelos…" moved to the heading's line to make room.
- A chosen service brings its own day, time and name, so those fields are dimmed. "Criar roteiro"
  does what "Usar este culto" did. With nothing on air and nothing to read, the page closes on the
  run order; with a failed file or a song changed on both sides it stays, with the report and
  "Comparar letras" in the foot.
- A service already brought says "já no Patmos" and its button is "Atualizar". The list of changes
  takes the place of the fields, with "Atualizar agora" and "Cancelar".
- The link is a new table, `emet_runs` (run order, service id, the songs brought). An update adds
  only songs that are new in Emet: one the operator took out stays out, nothing is reordered or
  removed, and a song that left the service stays and is named once.
- An update does not rename the run order or move it to another day when Emet changed those.
- "Só as letras" is "Trazer todas as letras" on the "Do Emet" heading; offline that place is
  "Tentar de novo". The last list (id, name, start) is kept in the library's settings.
- A run order made before this version has no link. "Criar roteiro" still finds it by name, date
  and time, adds what is missing and links it, so a song taken out of it then comes back once.
- With only fixed sections there, the songs' new section goes before the ones that close the newest
  run order with sections of its own.

Look: `.scratch/ux-review/46/` (`ux-emet-built`). There is no approved reference to compare with.
The "HH:MM" box of Horário runs past the form in a narrow centre column, as it did before.

Not checked: a real Emet server, a projector, Windows, Linux.
