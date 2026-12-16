# 02 The lock in the header, and the event menu's header

Status: open
Blocked by: 01
Design: ../reference/run-order-states-pt-br-1080.png (the header of every column; column 5 for the menu), ../notes.md#two-modes-montar-and-rodar, ../notes.md#event-header-and-menu

## What

In `toolbar` and `header_parts` of `crates/patmos/src/app/view/run_order.rs`. The draft is
`header` and `event_menu` in `run_order_design.rs`.

- **The lock button:** a ghost `IconButton`, `CONTROL` square, `space::XXS` left of "⋯", same
  vertical centre. Unlocked: `Icon::LockOpen`, tip "Travar para rodar" / "Lock to run". Locked:
  `Icon::Lock`, `.on(true)`, tip "Destravar para montar" / "Unlock to build". A press pushes
  `Intent::ToggleLock`. The title's right edge is the lock's left edge minus `space::SM`.
  `header_parts` returns the lock's rectangle too.
- **The event menu loses its lock entry.** The rest keeps its order and enable rules: Nova seção
  (not when locked), Salvar como modelo, Sobrescrever modelo, separator, Fechar evento (red).
- **The menu's header:** two lines above the entries, then a separator. The date in
  `metrics.strong(TextRole::Small)`, `text.primary`; the item count in `TextRole::Small`,
  `text.muted`. Today's `State::meta` holds both: split it into `date` and `count` fields of
  `State` (the loader builds them) and drop the `#[allow(dead_code)]`. If the kit `Menu` has no
  two-line header, add one to `patmos-kit` (`MenuBody::header(title, detail)`) with a gallery
  cell, in this ticket.
- New i18n keys in `crates/patmos/i18n/pt-BR.ftl` and `en.ftl` for the two tips. Remove the
  keys that only the lock entry used.

## Done when

- Behaviour: `event_entries` has no lock entry, tested locked and unlocked; the lock button
  pushes `ToggleLock` (headless test); the menu header shows the date and count.
- Fit: a long event name truncates before the lock at 252 wide, in both languages.
- Look: `scripts/view-screenshots.sh run-order-built`; the header row of each reference column matches (lock open and lit), and column 5's open
  menu matches. List every difference below.
- `scripts/check.sh` passes.

## Notes from implementation
