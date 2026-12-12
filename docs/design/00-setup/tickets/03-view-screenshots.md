# 03 The view screenshot script

Status: open
Blocked by: 02
Design: none; `../../plan.md`, "3. Tickets" (the "Look" line of every UI ticket runs this)

## What

`scripts/view-screenshots.sh <screen|all> [folder] [--compare <reference-folder>]`, the command every UI ticket's "Done when"
uses to see what was built.

- A thin wrapper over ticket 02: sets the macOS libarchive env as `scripts/gallery-screenshots.sh`
  does, runs `cargo run -q -p patmos --features design -- --design <screen> --screenshots <folder>`,
  and prints the folder and the files written.
- Default folder: `target/design/<screen>` (git-ignored through `/target`).
- With `--compare <reference-folder>`: after saving, print, for each reference
  PNG, the path of the new PNG with the same name, or `missing: <name>`. It does not compare
  pixels; it only pairs the files so they can be opened side by side.
- A line in `docs/ui-guidelines.md`, section 6, next to the gallery screenshots, saying what the
  script does and that its PNGs are not compared by any test.

## Done when

- `scripts/view-screenshots.sh main` writes the 8 PNGs of ticket 02 into `target/design/main`.
- `scripts/view-screenshots.sh main target/design/main-b` writes them there.
- `--compare` against a folder holding two of those PNGs plus one extra name prints two pairs and
  one `missing:` line.
- `scripts/check.sh` passes.

## Notes from implementation
