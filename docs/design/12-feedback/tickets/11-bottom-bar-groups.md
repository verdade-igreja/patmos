# 11 The checklist and the command keys are separate groups

Status: open
Design: owner, 2026-12-18: "there should be some visual separation between the checklist and the
shortcut buttons. It feels like we are not really using the Mac-like styling to help us."
Today: the bottom bar (../reference/today-main-pt-br.png): "Checklist" and its thin
progress bar on the left, then F1…F6 keys, all on one colour.

## What

- The bottom bar's left part, under the run-order column, is the checklist: it sits on the
  run-order column's surface and ends with a full-height 1 px `border.subtle` hairline aligned
  with the column's right edge (the same line as the column divider above), so it reads as the
  foot of that column.
- The checklist reads as one control: a Ghost button with a CheckSquare-style icon, "Checklist",
  and the count "2/5" in `text.muted`, with the progress bar under it inside the same button.
- The command keys group, from the centre column's left edge: each key is a keycap + its word as
  today, grouped on a slightly raised `surface.panel` bar with `radius::MD`, and the Alt↑/Alt↓
  pair on the right separated by a hairline from F1–F6.
- Still rule: widths fixed, only colours change.

## Done when

- Tests: the checklist rect ends at the run-order column's right edge; the keys start after it;
  fit at 1280×680 and 960×510 in both languages.
- Look: `main` screenshots, both languages; describe.
- `scripts/check.sh` passes.

## Notes from implementation
