# 27 Notices that do not vanish or pile up

Status: open
Priority: P2
Size: M
Blocked by: none
Design: none needed; words, behaviour or an existing widget

## Problem

The app has one notice at a time, set from many places in `app/`. A new one replaces the last unread, so an import warning can hide a projection problem. None goes away by itself, so "Exportação pronta" sits there until closed. Success and failure look the same (`notice_line` marks only the background error as a warning).

## What

- Two kinds. **Info** leaves after 6 s (10 s with an action), and the time stops while the pointer is on it. **Problem** stays until closed and shows a warning icon.
- A queue: a problem comes before info; the same text twice shows once; "1 de 3" when more wait.
- Every call says which kind it is. The compiler enforces it.

## Done when

- Tests on a fake clock for time, order and repeats.
- The bar's rectangle never moves the centre.
- `scripts/check.sh` passes.

## Notes from implementation
