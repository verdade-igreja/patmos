# 69 Names for screen readers

Status: open
Priority: P3
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

Patmos is built without egui's accessibility feature (`Cargo.toml`), so a screen reader finds nothing in the window. ui-guidelines §5 asks for labels.

## What

- Turn the feature on and measure what it costs in size and frame time (docs/speed.md).
- Buttons with only an icon get a name, from the tip they already have.

## Done when

- A test finds every icon button of the main screen by name.
- Tried once with Orca or Narrator. Write down which.
- `scripts/check.sh` passes.

## Notes from implementation
