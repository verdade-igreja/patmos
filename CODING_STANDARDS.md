# Coding standards (judgement calls)

Mechanical rules live in tests and clippy, not here. See the source-guard test in `crates/patmos`
and `scripts/check.sh`. This file holds what a reviewer must judge.

## UI
- One component per job. Before adding a local helper in a screen, check `crates/patmos-kit/`; add to the kit if two screens need it.
- Buttons take a `Variant`; a view picks a `Purpose` (`app/view/purpose.rs`), never a variant or tone, and the kit names no app action. The kit is its own crate (egui only), so it cannot import `patmos_core` or the app, and carries its own assets. Red is only for Close and Delete. Cancel is neutral. Every confirmation is a full-window modal: Esc and a backdrop click are no, Enter is yes (never Enter on a danger dialog). A message with one answer is a kit `alert`.
- Sizes come from the token scale or `Metrics`; a literal `px(<number>)` in a view is a defect.
- Layout is absolute rects from `shell::regions`. Content never resizes its container; work sheets are the window minus `SHEET_MARGIN`.
- Same control, same look everywhere: a screen that restyles a kit widget is a defect unless the kit gains the variant.
- Fit tests (no snapshot tests) cover each sheet at 1280x680 and scale 0.75, in pt-BR and en.

## Known deviations (revisit)
- None open. Decided, not defects: menus and popups stay `Elevation::Raised` (the scale says "menus, popups and tooltips");
  the section autoplay gear no longer turns (only colours animate); row icon buttons are `Size::Sm` (24 px, the token
  step) where the old literal was 22. `DIALOG_W`, `DIALOG_H` and `sheet_parts` are `pub` only because the app's layout
  tests read them.
