# NN Title

<!-- Copy to docs/design/<NN-part>/tickets/NN-<name>.md. One region or widget per ticket.
     New kit widgets and tokens get their own ticket, before the screens that use them. -->

Status: open
Blocked by: none
Design: ../reference/<screen>-<state>-<lang>-<scale>.png, ../notes.md#<section>

## What

- The regions it touches (`shell::regions` in `crates/patmos/src/app/view/shell.rs`).
- The kit widgets it uses, and any new one.
- Every const with its value (a scale step from `patmos_kit::space`, `size` or `radius`, or a named
  number at the top of the view module).
- Where the draft lives (`crates/patmos/src/app/design/<part>.rs`) and where the real view goes.
- What it replaces in today's view.

The design's numbers, regions and widgets are binding. A change to any of them is written under
"Notes from implementation" with the reason.

## Done when

- Behaviour: <the tests that must exist and pass>.
- Fit: the view's fit test passes at 1280x680 and 960x510, in both languages.
- Look: `scripts/view-screenshots.sh <part>` renders the built view with the design fixture. Every
  reference PNG listed under "Design" has a new PNG of the same name. Open each pair and list
  every difference below, each one fixed or explained.
- `scripts/check.sh` passes.

## Notes from implementation

<!-- Filled in by the builder: differences from the reference, numbers changed and why,
     anything left open. -->
