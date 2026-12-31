# Design plan

How the owner and Claude design the operator interface and how Cursor builds it, and the order
in which the app is redesigned. Accepted 2026-12-12. Read [ui-guidelines.md](../ui-guidelines.md)
first; this page does not repeat it.

## Why this exists

Screens built from our designs did not look like the designs. The causes:

1. We designed in an HTML mock and Cursor rebuilt it in egui, where text metrics and layout
   differ. Our translate notes also called the mock's numbers "a starting point", so drift was
   allowed. The mock is gone, so nothing is left to compare against.
2. The design notes, spec and tickets lived in `.scratch/`, which is git-ignored and exists only
   in the main checkout. Cursor works in a worktree and never saw them.
3. No ticket asked for a look at the result. "Done when" listed behaviour tests only, and the app
   could not save a screenshot.
4. Designs reached Cursor as words, without a picture.

## The workflow

### Roles

- **Owner and Claude design.** One part of the app at a time, in egui, in a design screen (below).
  The owner approves it.
- **Claude writes the tickets** from the approved design, with the reference PNGs.
- **Cursor builds** one ticket at a time, in a worktree, and checks its screenshot against the
  reference before saying it is done.
- **Claude reviews** the branch: compares Cursor's PNGs with the reference and reports the
  differences. The owner decides and merges.

### 1. Design in egui

A design screen is the screen drawn with `patmos-kit` widgets and fixture data, in the app crate,
so it can call the real views and their `pub(crate)` helpers:

- Code under `crates/patmos/src/app/design/`, behind a cargo feature `design`, one module per part.
- Run: `cargo run -p patmos --features design -- --design <part>`; it opens the screen at the design
  size (1280x680) with a switch for language and scale.
- `-- --screenshots <dir>` saves one PNG per screen, state, frame and language, then
  exits, the way the gallery does (`scripts/gallery-screenshots.sh`). With `--no-window` nothing
  opens on the screen; `scripts/view-screenshots.sh` does this on a Mac.
- Each screen lists its frames, the window sizes it is drawn at, one pixel per point. The
  default is the design size at scale 1 and 0.75 (tags `1`, `0.75`). Since part 01 the target
  is **1920×1080** with 1280×680 as the smallest window (tags `1080`, `680`). The tag ends the
  PNG name.
- Each design module has two halves: a **fixture** (the data shown: a song, a run order, the
  states that matter) and a **draft view** (the layout code). Design code follows every rule in
  ui-guidelines.md, guard tests included, so the draft is already shippable code.
- Variants we are choosing between are separate screens (`<part>-a`, `<part>-b`) until the owner
  picks one.

The approved screen is the design. No HTML mock, no Figma.

### 2. Freeze the design

When the owner approves a part:

1. Save its PNGs to `docs/design/<NN-part>/reference/` (committed). Name them
   `<screen>-<state>-<lang>-<scale>.png`, e.g. `run-order-live-pt-br-1.png`.
2. Write `docs/design/<NN-part>/notes.md`: the decisions in words, what each state means, what is
   left open (marked **open**), and what it replaces in today's app.
3. Write the tickets (below). The numbers, regions and widgets in the design are binding unless a
   ticket says otherwise.

### 3. Tickets

Tickets for the UI live in `docs/design/<NN-part>/tickets/NN-<name>.md`, committed, so every
worktree has them. One region or widget per ticket. New kit widgets and tokens come first, in
their own ticket. Copy [ticket-template.md](ticket-template.md); its "Done when" always has the
look check: the built view's PNGs, rendered with the design fixture, opened next to each
reference, with every difference fixed or explained.

A ticket is marked done by setting `Status: done` in the file, on the branch.

### 4. Build (Cursor)

The prompt for Cursor is one line: *"Build `docs/design/<NN-part>/tickets/NN-<name>.md` in a worktree."*
Cursor finds the rest through:

- `AGENTS.md` (already read by Cursor), with a line pointing at this page.
- `.cursor/rules/ui.mdc`, applied to `crates/patmos/src/app/view/**`, `crates/patmos/src/app/design/**`
  and `crates/patmos-kit/**`: read ui-guidelines.md and the ticket's notes; open the reference PNGs
  before writing code; run the screenshot step and compare before saying done; never change a
  number in the design without saying so in the notes.

Moving the draft view into the real view is a move, not a rewrite: the layout code and its consts
come across, and the fixture is replaced by the real state. The design screen then draws the real
view with the fixture, so the same command shows the built result for later parts and reviews.

### 5. Review (Claude)

When Cursor finishes a ticket, the owner asks Claude to review the branch. Claude runs the
screenshot step, compares each pair with the reference, runs the critique walk from
[principles.md](principles.md), and returns a list of differences, each with the smallest fix. The
owner sends the list back to Cursor or merges.

## Phase 0: set up the workflow

Done before the first part. The tickets are in [00-setup/tickets/](00-setup/tickets/).

- **0.1 Docs and rules (Claude), done 2026-12-12.** [principles.md](principles.md) (the doctrine
  and the critique walk, moved from `.scratch/patmos-ui/` with the paths and theme slots fixed),
  [ticket-template.md](ticket-template.md), `.cursor/rules/ui.mdc` and the pointer in `AGENTS.md`.
  `.scratch/patmos-ui/` is no longer used.
- **0.2 The design harness (Cursor):** [02-design-harness.md](00-setup/tickets/02-design-harness.md).
  The `design` feature, `--design <screen>`, `--screenshots <dir>`, and a sample screen of today's
  main window.
- **0.3 The view screenshot script (Cursor):** [03-view-screenshots.md](00-setup/tickets/03-view-screenshots.md).
  `scripts/view-screenshots.sh`.

Until 0.3 is done, a ticket's look check cannot run; 0.2 and 0.3 check their own PNGs by hand.

## Phase 1: the parts, in order

One part at a time: design, freeze, tickets, build, review, merge, then the next. The order
starts where the operator spends the service; the owner may reorder.

| NN | Part | Today's code |
| --- | --- | --- |
| 01 | Shell: regions, top bar, notice bar, floating panel and sheet frames. Designed 2026-12-12: [notes](01-shell/notes.md), [tickets](01-shell/tickets/) | `shell.rs`, `top_bar.rs`, `floating.rs` |
| 02 | Run order panel and checklist. Designed and built 2026-12-16: [notes](02-run-order/notes.md), [tickets](02-run-order/tickets/) | `run_order.rs`, `run_order/` |
| 03 | Centre: the open item (song slides, graph, deck, video). Designed 2026-12-16 and built 2026-12-17: [notes](03-centre/notes.md), [tickets](03-centre/tickets/) | `centre/`, `viewer.rs` |
| 04 | Monitors, transport and strip. Designed 2026-12-17: [notes](04-monitors/notes.md), [tickets](04-monitors/tickets/) | `monitors.rs`, `transport.rs`, `viewer.rs` |
| 05 | Song detail, song editor, arrangement | `song_detail.rs`, `song_editor.rs`, `arrangement.rs` |
| 06 | Libraries: songs, slides, media, backgrounds | `library.rs`, `backgrounds.rs`, `bg_preview.rs` |
| 07 | Events: new, open, types, church events (run setup) | `run_setup.rs` |
| 08 | Templates and text models | `text_models.rs` |
| 09 | Announcements and recording | `announcements.rs`, `recording.rs` |
| 10 | Settings pages: phone, OBS, sound, output, diagnostics, updates | `settings.rs`, `placeholder.rs` |
| 11 | Fundo animado (was Plugins) and Emet. Critique and design 2026-12-17: [critique](11-plugins/critique.md), [notes](11-plugins/notes.md), [tickets](11-plugins/tickets/) | `view/settings.rs` (plugins, Emet), `app/emet.rs` |
| 13 | Fundos panel: full width, rows, search, expanded. Tickets written 2026-12-22, **not to be started until the owner says so**: [notes](13-fundos-panel/notes.md), [tickets](13-fundos-panel/tickets/) | `shell.rs`, `backgrounds.rs`, `app/backgrounds_panel.rs` |
| 14 | Fundo animado editor: the church-backdrop controls. Tickets written 2026-12-22, **not to be started until the owner says so**: [notes](14-fundo-editor/notes.md), [tickets](14-fundo-editor/tickets/) | `view/fundo.rs`, `backdrop.rs`, `patmos-backdrop` |
| 15 | UX audit: safety, speed and ease across every screen. Tickets written 2026-12-26: [notes](15-ux/notes.md), [tickets](15-ux/tickets/) | whole app |
| 16 | One library for lyrics, images, videos, fundos animados, slides and announcements. Approved 2026-12-30: [notes](16-library/notes.md), [tickets](16-library/tickets/) | `view/library.rs`, `app/library_panel.rs`, `view/fundo.rs`, `view/backgrounds.rs` |

Parts 05–10 start from the wireframes in [wireframes/](wireframes/notes.md) (drawn 2026-12-17
at 1280×680; flow review in [flows.md](wireframes/flows.md)). Each part's design session turns
its wireframe pages into the design screen with real widgets; the wireframes' markers and the
owner's decisions there are inputs, not a frozen design. The scale proposal (`MAX_SCALE` 1.5 and a
"Tamanho" setting) is superseded: since 6fb8e41 the operator UI is capped at 100 % and the
"Tamanho" setting is removed.

Each part starts with a critique of today's screen (screenshots from the design harness, walked
against principles.md), so the design session begins from what is wrong, not from a blank page.

## What this replaces

- `.scratch/patmos-ui/` (skill, mockup.md, translate.md) and the HTML mock: replaced by this page,
  `principles.md` and design screens.
- `.scratch/ui-redesign/` and `.scratch/ui-mock-port/` specs: kept as history. Requirements from
  `mock-requirements.md` that still hold are carried into a part's `notes.md` when that part is
  designed, not before.
- Snapshot tests are still not used: the PNGs are reviewed by eye, by Cursor and by Claude.
