# 02 Top bar

Status: open
Blocked by: 01
Design: ../reference/shell-live-pt-br-1080.png, ../reference/shell-live-en-680.png, ../notes.md#top-bar

## What

The top bar's new layout in `crates/patmos/src/app/view/top_bar.rs`, in `Regions::top`.

- Brand "Patmos", strong `TextRole::Body`, in an 88 wide slot (`BRAND_W`).
- The seven root menus as ghost `Button`s, `Size::Sm`, `Width::Fit`. Under a **1600** wide
  window (`MENUS_FOLD_W`, design points), one ghost "Menu" `Button` with `Icon::List`,
  `Size::Sm`, opens a menu whose entries are the seven roots. Each opens its submenu as
  today. The menu entries and their intents do not change.
- After a `space::XXL` gap, the on-air status: an amber pill (`theme.emphasis`, text
  `surface.bg`, strong `TextRole::Small`, `space::SM` padding, `radius::SM`) with "AO VIVO" /
  "LIVE", then the open item and its position (`"{title}  {n} / {count}"`) in strong body
  text in `theme.emphasis`, truncated to the room left. Nothing when nothing is live. Reuse
  `on_air_text` for the words.
- Right-aligned, the seven shortcuts as `patmos_kit::shortcut_button`, 112 wide
  (`SHORTCUT_W`), `space::XS` apart, in the order F1, F2, F3, F4, F5, F6, A. Auto is `strong`.
  Their labels, `on`, `enabled` and `warm` come from today's state (`enables`, `tick_on`), as
  now.
- Replaces `layout_widths`, `status_room` and the current status placement. Delete what is
  left unused.
- The draft: `top_bar_design` and `on_air` in `shell_design.rs`.

## Done when

- Behaviour: a test that the menus fold under 1600 and not at 1600. A test that the keys'
  rectangles are the same with Auto on and off, and with nothing live (Still rule).
- Fit: at 1280×680 in English, the status and the keys do not overlap, and the longest
  fixture title truncates.
- Look: the top bar in the four reference PNGs matches. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation
