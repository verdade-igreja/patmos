# 09 The logo in the top-left corner

Status: done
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

- Built by Claude (Grok's weekly limit was reached).
- `view/top_bar.rs`: a 20 pt square mark (the window icon, `crate::icon::window_icon`, loaded once
  into a texture kept in the context) at the bar's left padding, centred on the row; "Patmos"
  follows after a `space::SM` gap. The menus move right by the mark and the gap; the fold width
  test still holds. `TopOut.logo` is read by the bar test, which checks size, centring and order.
- Look (`bars`, both languages, 1080 and 680): the mark reads as the app icon beside the word, the
  menus keep their spacing, nothing else moves.
