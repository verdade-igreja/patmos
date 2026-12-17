# 01 Programa and the monitors-built screen

Status: done
Blocked by: none
Design: ../reference/monitors-idle-pt-br-1080.png, ../reference/monitors-song-pt-br-1080.png, ../reference/monitors-black-pt-br-1080.png, ../reference/monitors-no-projection-pt-br-1080.png, the same at 680, ../notes.md#programa

## What

- **The look check's screen, first:** add the design screen `monitors-built`
  (`crates/patmos/src/app/design/monitors_built.rs`, registered in `design/mod.rs` after
  `monitors`). It draws today's window as `monitors` does (`centre_today::draw_with`) and the
  real right column and strip from the same fixture, with the same states and `FRAMES`. Share the
  fixture with `design/monitors.rs` rather than copy it. Its PNGs then compare one-to-one with
  `docs/design/04-monitors/reference/`, for this ticket and the next four.
- **Programa's heading row** (`HEADING_H` = 22): "Programa" in strong body `text.primary`; at its
  right the cleared badge while black, text or background is cleared: `clear_badge`'s text, strong
  small `black_text` on `warm_fill`, `radius::SM`, `PILL_H` = 18 high, `space::SM` side padding.
- **The picture:** 16:9, full width inside `space::MD`. Remove `monitors::overlay` and
  `shell::monitor_overlay` (the red "AO VIVO" pill and the background name on the picture).
- **The outline:** `LIVE_STROKE` = 2 `emphasis`, outside, only while something is on the output
  and the projector window is open (Ver ▸ Projeção, F7). Otherwise 1 px `border.control`. Today's
  always-on amber stroke in `shell.rs` goes.
- **The caption in the picture**, first match: projector closed → "Projeção desligada · F7" /
  "Projector off · F7" (new i18n key) over the picture dimmed with `surface.bg` at 90 %; nothing on
  air → `nothing-live`; black → `badge-black`. `live_monitor_caption` no longer returns the text and
  background flags (they are in the badge).
- Keep the info row's height reserved under the picture (`INFO_H` = 22, after `space::SM`);
  ticket 02 fills it. Today's auto strip and frozen notice may stay in it until then.
- Draft: `column` in `crates/patmos/src/app/view/monitors_design.rs`. Real view:
  `view/monitors.rs`, `view/shell.rs` (the right column's regions, `live_slot_height`),
  `right_column.rs`.

## Done when

- Behaviour: tests that the outline is live only when something is on air and the projector is
  open; that the caption follows the order above (projector, nothing, black) and is `None` for text
  or background cleared alone; that the badge lists the flags as `clear_badge` does.
- Fit: 1280×680 and 960×510, both languages: the badge and "Programa" never overlap (the badge
  wins; the heading ellipsizes), and the caption fits the picture.
- Look: `scripts/view-screenshots.sh monitors-built`; Programa in the four references above, at
  1080 and 680, both languages, matches. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation

- Programa's heading, cleared badge, picture, outline and caption match the four references (idle, song, black, no-projection) at 1080 and 680, in pt-BR and en. Compared `target/design/monitors-built/` with `docs/design/04-monitors/reference/`; that region is the same pixels.
- The info row is reserved (`INFO_H` after `space::SM`) but still empty of "Fundo:" / "Background:". On song, black and no-projection the reference prints the background name there in small `text.soft`. Ticket 02 fills the row. Today's auto strip and frozen notice still occupy it when those states are on.
- Próximo is still today's: the picture is the full column width, the outline is 1 px `border.control`, and idle does not say "Nada no ar" / "Off air" inside it. The reference is `NEXT_RATIO` wide with a `border.subtle` outline and that caption. A later ticket.
- The Fundos strip is still today's: the four encaixe buttons stay, and a chosen tile keeps today's outline. A later ticket.
- The 1 px rule on the column's left edge is gone. The approved column is flat `surface.bg`; the draft fills over that line, and the references have no separator there.

