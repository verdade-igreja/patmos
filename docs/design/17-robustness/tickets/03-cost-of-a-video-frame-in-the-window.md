# 03 What one video frame costs the operator window

Status: done
Blocked by: 01

## Why

A video frame still lays out the whole operator window, to repaint Ao vivo (`.scratch/smooth-picture`, ticket 03, boxes left unmet).

## What

Measure processor time per frame with a long run order, a large library open, and Programa floating (15-ux/84). Then decide, with the numbers, whether anything is worth changing.

## Done when

- The numbers and the decision are written here.
- Any change has a test or a measure that fails without it.

## Notes from implementation

`scripts/measure-frames.sh window`, 2027-01-01: one operator frame (laid out and tessellated at 1920×1080, no graphics card) with 61 rows in the run order, 2001 songs and Programa floating takes 0.69 ms of processor time in the median, 0.77 ms at most; with the song library open, 0.50 ms and 1.05 ms.

Decision: change nothing. That is under 5 % of the 16.7 ms a frame has.

