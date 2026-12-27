# 62 "Usar este culto" fills the wrong run order

Status: built
Priority: P1
Size: M
Blocked by: 39
Design: none needed; words, behaviour or an existing widget

## Problem

"Usar este culto" promises the lyrics, the media and the run order of the service. It adds the missing songs to whichever run order is open (`finish_use`, `app/emet.rs`), places no media, and if the operator changes run order during the download, the songs land in the new one. Preparing next Sunday during today's service mixes the two.

## What

- The songs go into a run order with the service's name and date. When one exists it gets only what is missing; if not, it is made.
- With nothing on air it opens at the end. With something on air it does not, and the notice says "Roteiro pronto: <culto>" with "Abrir".
- The text says what really comes: the media goes to Biblioteca, not into the run order.

## Done when

- Tests: twice in a row adds nothing the second time; another run order open; the run order changed during the download; something on air; the run order locked.
- The run order that was open is not touched.
- `scripts/check.sh` passes.

## Notes from implementation

Emet fills the run order with the service's own name, date and time, or creates it. With nothing on air it opens; otherwise the notice "Roteiro pronto: <culto>" has "Abrir", which asks first.
