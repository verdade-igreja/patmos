# 09 The logo in the top-left corner

Status: open
Design: owner, 2026-12-18: "I'm missing the logo on the app on the left top corner."

## What

- `view/top_bar.rs`: before the "Patmos" word, the app mark from `assets/icon/patmos-128.png`
  (the window icon, `icon.rs`) drawn as a texture at `LOGO` 20 × 20 design points, `radius::SM`,
  vertically centred, `space::SM` before the word. Load the texture once (cache in egui memory or
  the app) and pass it to the view; the headless tests may pass none (the slot stays the same
  size: still rule).
- The menus shift right by the logo's width plus the gap; the narrow-window fold keeps working.

## Done when

- Tests: the logo slot is 20×20 at the left; menu rects at 1280 and 960 still fit in both
  languages.
- Look: `scripts/view-screenshots.sh main` and `bars`; describe.
- `scripts/check.sh` passes.

## Notes from implementation
