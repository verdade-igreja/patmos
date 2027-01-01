# 04 Stay light

Status: open
Blocked by: none

## Why

Nothing says how big or slow Patmos may get. A release build of 2026-12-27 was 228 MB on Linux, with line tables.

## What

- Measure: time to the window, memory idle and with a video on air, processor use idle, size of each installer.
- Find what weighs most (debug lines, shipped pictures, libraries) and propose what to cut, with the gain of each.
- Set a limit for each number.

## Done when

- Numbers, limits and proposals are written here. Cutting anything a person would miss waits for the owner.
- A check fails when a limit that can be measured on CI is passed.
