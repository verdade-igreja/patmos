# Coding standards (judgement calls)

Mechanical rules live in tests and clippy, not here. See the source-guard test in `crates/patmos`
and `scripts/check.sh`. This file holds what a reviewer must judge.

## UI
- One component per job. Before adding a local helper in a screen, check `crates/patmos-kit/`; add to the kit if two screens need it.
- Buttons take a `Variant`; a view picks a `Purpose` (`app/view/purpose.rs`), never a variant or tone, and the kit names no app action. The kit is its own crate (egui only), so it cannot import `patmos_core` or the app, and carries its own assets. Red is only for Close and Delete. Cancel is neutral. Every confirmation is a full-window modal: Esc is no, Enter is yes (never Enter on a danger dialog).
- Sizes come from the token scale or `Metrics`; a literal `px(<number>)` in a view is a defect.
- Layout is absolute rects from `shell::regions`. Content never resizes its container; work sheets are the window minus `SHEET_MARGIN`.
- Same control, same look everywhere: a screen that restyles a kit widget is a defect unless the kit gains the variant.
- Fit tests (no snapshot tests) cover each sheet at 1280x680 and scale 0.75, in pt-BR and en.

## Known deviations (revisit)
- Modal backdrop click does not cancel.
- Menu frame is Raised.
- Import report has two Close buttons (no single-button modal); a long report clips.
- Detail panel takes a column, so opening it shrinks the topic.
- Arrangement sheet, event and connection topics have no fit test.
- The source guard does not yet cover `TextEdit::`, `on_hover_text` or `Color32::from_*` in `app/`; a few views still
  use them (song centre text edits, hover tips, translucent black and accent tints).
