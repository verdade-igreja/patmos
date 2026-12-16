# 03 The view screenshot script

Status: done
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

The harness only names its screens in the error for an unknown name, so `--design-list` prints the registry (`main`, then `shell`) and exits. `all` runs `--design` once per name into `<folder>/<screen>`.

`scripts/view-screenshots.sh main` wrote the 8 PNGs into `target/design/main`: scale `1` is 1280×680 and scale `0.75` is 960×510. `scripts/view-screenshots.sh main target/design/main-b --compare <folder>` wrote the same 8 into `target/design/main-b`. The reference folder held `main-live-pt-br-1.png`, `main-nothing-open-en-0.75.png` and `extra-name.png`. After the files, the script printed:

```
missing: extra-name.png
target/design/main-b/main-live-pt-br-1.png <folder>/main-live-pt-br-1.png
target/design/main-b/main-nothing-open-en-0.75.png <folder>/main-nothing-open-en-0.75.png
```

`scripts/view-screenshots.sh all target/design/all-out` wrote those 8 under `all-out/main` and the 4 shell PNGs under `all-out/shell` (`shell-live-pt-br-1080.png`, `shell-live-pt-br-680.png`, `shell-live-en-1080.png`, `shell-live-en-680.png`).

`scripts/check.sh` passed.
