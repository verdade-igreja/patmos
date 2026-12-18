# 15 The centre shows what you open last (PRIORITY)

Status: open
Design: owner, 2026-12-18: "if I opened the configuration for Emet and then I try to open something
else that would be on the center, it doesn't replace it. So I have to click on Voltar to be able
to open a different thing. I think the behavior is wrong. It should allow me to move anything into
the center as I am opening stuff. That's the priority."

## The rule

The middle column always shows **the last thing the operator opened**. Opening something never
needs "Voltar" first. "Voltar"/Esc still work as today.

## Today

- A menu topic (Configurações and its rows such as Emet, the Biblioteca topics, Roteiro, Anúncios
  …: `floating.topic()`) and a page (`App::page`: song page, editor, Nova música, Aparência da
  letra) are drawn over the middle column (`view/shell.rs` `show_topic`, `centre.page`).
- `open_page` closes the topic; `settle_middle_column` lets a later topic win over a page. But
  selecting things whose content belongs in the centre does **not** clear the topic or page: e.g.
  `Action::SelectItem` → `sidebar.rs` `select_item` only sets the selection, so the item's slides
  stay hidden behind the Emet settings page.

## What

- Find every operator gesture that puts content in the centre and make it take the column:
  at least clicking / double-clicking a Roteiro item (`Action::SelectItem`, `Row`, `Node`,
  `Chip` if they come from outside the centre), opening a song or media from the Biblioteca
  (side panel or topic), choosing an item in the Roteiro topic, keyboard moves that change the
  open item. Grep `select_item`, `load_song`, `open_page`, `floating.open_topic` to find them.
- Add one helper (e.g. `App::take_middle_column()`) that closes the open topic and the open page,
  and call it from those paths. A page with an unsaved draft keeps today's guard
  (`page_guard_close`): it asks first, and the new content shows once the operator leaves the
  draft — don't drop drafts silently.
- Don't close a topic for gestures that don't change the centre: going live from the Roteiro
  with the projector (`go_live`, double click in Rodar) should still show the item in the centre
  too, so it also takes the column. Clicks *inside* the topic/page itself (e.g. a settings row,
  a library row inside the library topic that ticket 12 makes highlight-only) keep it open.
- An announcement topic saves quietly when it closes (see `leave_page`); keep that behaviour
  on this path.
- Remote (phone) actions must not close the operator's open topic.

## Done when

- Tests (app-level, `crates/patmos/src/app/tests.rs` style):
  - Emet settings open → select a Roteiro song → no topic open, the centre shows its slides.
  - A song page open → select another Roteiro item → page closed.
  - A song editor with an unsaved change → select a Roteiro item → the guard asks; the page stays
    until answered.
  - Biblioteca topic open → open a song from it → the song shows in the centre.
  - A click inside the settings page keeps it open.
- `scripts/check.sh` passes.

## Notes from implementation
