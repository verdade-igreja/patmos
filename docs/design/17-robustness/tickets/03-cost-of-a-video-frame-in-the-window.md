# 03 What one video frame costs the operator window

Status: open
Blocked by: 01

## Why

A video frame still lays out the whole operator window, to repaint Ao vivo (`.scratch/smooth-picture`, ticket 03, boxes left unmet).

## What

Measure processor time per frame with a long run order, a large library open, and Programa floating (15-ux/84). Then decide, with the numbers, whether anything is worth changing.

## Done when

- The numbers and the decision are written here.
- Any change has a test or a measure that fails without it.
