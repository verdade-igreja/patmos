# 77 The section's autoplay goes inside "⋯"

Status: built
Priority: P2
Size: S
Blocked by: none
Design: direct

## Problem

Asked for by the owner, 2026-12-27: "on sections, let's move the gear icon to be an item inside the three dots."

A section's header has two small buttons side by side, the gear (autoplay) and "⋯" (`auto_gear` and `menu`, `view/run_order.rs`). Two menus on one row make people guess which one holds what they want.

## What

- The gear leaves the header. The section's "⋯" gets "Autoplay da seção…", which opens the autoplay menu in the same place, with what it has today.
- The right click on the header has it too: both list the same entries.
- **Locked roteiro.** The gear works today while the roteiro is locked, because autoplay is for the service itself. So "⋯" stays on a section's header when locked, with only the autoplay entry usable; the others are dimmed.
- **Autoplay running.** The gear is lit warm today while it runs. That sign moves to "⋯", which is lit the same way and whose tip says that the autoplay is on.
- The title takes the room the gear leaves. The header's parts never move with the state.

## Done when

- Tests: the entry opens the autoplay menu, from "⋯" and from the right click; locked, only autoplay acts; the lit "⋯" while it runs, in the same rectangle; the "Anúncios" section, which has no autoplay, does not show the entry.
- The old gear tests are changed to this, not dropped.
- Look: `scripts/view-screenshots.sh` PNGs before and after, differences listed.
- `scripts/check.sh` passes.

## Notes from implementation

Built as written. The gear is gone; "Autoplay da seção…" is the first entry of the section's "⋯", which is lit while the autoplay runs, also with the run order locked.
