# 27 Notices that do not vanish or pile up

Status: built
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

## Built

- Info and problem, one queue (`app/notices.rs`). Problems show first. Within a kind the newest shows first (not the oldest): what the operator just did is answered at once, and the older ones are counted ("1 de 3") and follow.
- Info leaves after 6 s, 10 s with a button; the time stops under the pointer and does not run while another notice is in front.
- A problem has a warning icon and the warm bar. "New screen connected" (with "Usar como tela da igreja"), "no projector" and the crash offer are problems, so they wait for an answer.
- A new offer ("Desfazer") takes the earlier offer's place in the queue.
- The bar's rectangle is as before, over the foot of the centre.
