# 65 A presentation clicker works without setup

Status: open
Priority: P2
Size: S
Blocked by: 30
Design: none needed; words, behaviour or an existing widget

## Problem

Many churches use a slide clicker. Next and back usually send Page Down and Page Up. The start button on many models sends F5, which is Congelar in Patmos, and the blank button sends ".", which does nothing. This is general knowledge and was not tried with a device here. With a video live, Page Up and Page Down are ignored.

## What

- Write down first what two or three real clickers send.
- "." does what B does.
- F5 from a clicker must not freeze the wall by accident. Propose the smallest fix after the list above.
- The shortcuts page (ticket 30) has a line about clickers.

## Done when

- Tried with a real clicker. The models are written here.
- Tests for the keys it sends, from both windows.
- `scripts/check.sh` passes.

## Notes from implementation
2026-12-31: only the part that needs no device is built: "." does what B does, from both
windows, and the shortcuts page has the clicker line. Still open: trying two or three real
clickers, writing the models here, and then choosing the fix for F5 (a start button that sends
F5 still freezes the wall). Page Up and Page Down are still ignored with a video live.
