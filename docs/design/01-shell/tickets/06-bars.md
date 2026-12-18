# 06 Thin top bar and the bottom command bar

Status: done
Blocked by: none
Design: ../reference/bars-live-pt-br-680.png, ../reference/bars-frozen-pt-br-1080.png,
../reference/bars-nothing-open-en-680.png (and the other `bars-*` PNGs), ../bars.md

## What

- **Regions** (`shell::layout` in `crates/patmos/src/app/view/shell.rs`):
  - `TOP_H` 48 → 36.
  - A new `bottom` region, `BOTTOM_H` 32, the full window width at the bottom. The body
    (panel, centre, fundos strip, monitors) sits between `top` and `bottom`.
  - `window_metrics` keeps reading the whole window size, so the scale does not change.
  - Update the region tests (`regions_tile_the_window_and_stay_inside_it` and the others) for
    the new region.
- **Top bar** (`view/top_bar.rs`): it draws the brand, the menus (folded under 1600, as today)
  and the on-air pill and title, vertically centred in 36. The shortcut strip leaves it, along
  with `SHORTCUT_W` and the `commands_w` room. The status area runs to the bar's right edge, or
  to the window buttons when `captions` is on.
- **Bottom bar** (new `view/bottom_bar.rs`, drawn by `shell::frame` in `laid.bottom`):
  - Fill `surface.panel`, no border line (surfaces separate regions, ui-guidelines §8).
  - Under the run order column (the panel's width): the checklist bar, moved from
    `run_order::show` (`checklist::show` and `CHECK_BAR_H`). `run_order::parts` loses its
    footer, so the list runs to the column's bottom. The open checklist floats upward from the
    bar, over the run order, and moves nothing.
  - From the centre column's left edge plus `space::LG`: F1 to F6, each a key cap
    (`KEY_CAP_W` 24 × `KEY_CAP_H` 18, `radius::SM`, `surface.keycap`, 1 px `border.control`,
    the key in `TextRole::Key`) then `space::SM` and the word in `TextRole::Small`
    (`text.soft`). Commands are `space::XL` apart. The words and the second labels are today's
    (`shortcut-*`, "Descongelar" and the others).
  - Dimmed (`keycap_dim`, `border.subtle`, `text.disabled`) when `top_bar::enables` says the
    command would do nothing. On (F5 frozen, F2 hidden text, F3 black): the cap is
    `accent.base` with `accent.on` ink. F6 while an announcement is on air keeps today's warm
    look on the cap.
  - Each command is a click target the full height of the bar, with today's intents and tips.
  - Prefer a kit widget for "key cap and word" (`patmos_kit::command_key`, its own commit with
    a gallery row) over painting in the view.
- **Auto hidden:** add `const AUTO_SHOWN: bool = false` next to the commands. Off, the bar draws
  no Auto, `keys.rs` ignores the A key (`KeyAction::Auto`), and the auto bar under the old
  button is not drawn. The code and its tests stay; the tests run with the switch on where they
  need it.
- **Draft:** `crates/patmos/src/app/design/bars.rs`. When the real bars exist, make the `bars`
  screen draw the real frame with no overlay (or retire it), and re-render `main`.
- **Replaces:** the shortcut strip in `top_bar::show`, the checklist footer in
  `run_order::show`, and the A key.

## Done when

- Behaviour: tests that the bottom bar's rectangles do not depend on the state (lit, dimmed,
  frozen label), that a click on F1–F6 sends today's intents, that A does nothing while
  `AUTO_SHOWN` is false, and that the checklist still ticks.
- Fit: the frame's fit test passes at 1280×680 and 960×510, in both languages; the six
  commands fit before the right column at 1280.
- Look: render `main` and `centre-built` and compare their bars with the `bars-*` references.
  Every difference is fixed or explained below.
- `scripts/check.sh` passes.

## Notes from implementation

- The bottom bar is drawn by `shell::frame` itself (`bottom_parts` splits it), not a new
  `bottom_bar.rs`: the commands are `top_bar::show_commands` (they share the specs, tips and
  intents with the old strip), and the checklist is still `checklist::show`, now given the
  bar's left part by `run_order::show(.., check_bar, ..)`. `run_order::parts` has no footer.
- `patmos_kit::command_key` pads its cap by `space::SM` inside the click target; the row
  starts that much early and the commands sit `space::XL − 2·SM` apart, so cap and word land
  where the draft put them.
- `AUTO_SHOWN` is a const; the tests that cover Auto draw it through `Harness::with_auto`.
- Look check (`bars`, `main`, `centre-built`, `song`, both languages, 1080 and 680):
  - Same as the references: the 36 top bar, the bottom bar, the cap and word look, F5 on
    (`accent.base`) when frozen, the run order list running down to the bar.
  - The checklist reads "Checklist" with an empty track: the design fixture has no checks.
    The references show "2 de 5", drawn by the draft.
  - F5 keeps the width of "Descongelar" while it says "Congelar" (Still rule), so the gap
    before F6 is wider than in the draft.
  - The top bar's menus are today's real roots and font; the draft painted a shorter list.
  - The `bars` design screen now draws the real frame. It keeps `in_frame` for part 05's
    drafts, and paints only the draft Alt ↑ / Alt ↓ keys when a page is open.
