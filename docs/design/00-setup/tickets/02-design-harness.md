# 02 The design harness

Status: open
Blocked by: none
Design: none (this ticket builds the tool that makes designs); `../../plan.md`, "1. Design in egui"

## What

A way to draw any operator screen with fixture data, without a database, an output window or a
library folder, and to save it as PNGs. Every later design and every later UI ticket depends on it.

- **Feature.** A cargo feature `design` in `crates/patmos/Cargo.toml`, off by default. With it,
  `main.rs` accepts `--design <screen>`, which opens the design window instead of the operator app
  (the other flags are ignored). Without the feature the flag does not exist.
- **Code.** `crates/patmos/src/app/design/` (`mod.rs` plus one module per part), compiled only with
  the feature. It lives inside the app crate so it can call the real views and their `pub(crate)`
  helpers. A design screen is a name, a list of states, a **fixture** (the in-memory state that
  screen shows in each state) and a draw function. Build fixtures in memory, the way the views'
  tests build theirs (`app/run_setup/tests.rs`, `fixture()`).
- **Window.** 1280x680 points. A small strip outside the drawn area, or keys, to switch screen,
  state, language (pt-BR, English) and scale (1, 0.75 = 960x510, through `window_metrics`). The
  screen itself is drawn exactly as the app would draw it at that size.
- **Screenshots.** `--design <screen> --screenshots <dir>` (and `--design all`) saves one PNG per
  state, language and scale, named `<screen>-<state>-<lang>-<scale>.png` (`lang` is `pt-br` or
  `en`, `scale` is `1` or `0.75`, e.g. `main-live-pt-br-0.75.png`), then exits. Reuse the gallery's
  capture (`crates/patmos-kit/examples/gallery.rs`: settle frames, `ViewportCommand::Screenshot`,
  save). Move the shared part into `patmos-kit` (egui only, e.g. behind a `shots` feature) so the
  gallery and the harness use one implementation; the gallery keeps working as before.
- **Sample screen `main`.** Today's main window, drawn by today's real views, with a fixture: a
  run order of four items (two songs, a media item, a deck), the first song open in the centre with
  slide 2 live, a background set. States: `nothing-open` (run order shown, nothing open or live)
  and `live` (as above).
- The design code follows ui-guidelines.md and the guard tests in `app/guards.rs` like any view.

## Done when

- Behaviour: a test builds every registered screen's fixture for every state and draws it once
  in a headless egui context at 1280x680 without panicking. `cargo build -p patmos` without the
  feature does not compile any of `app/design/`.
- Look: `cargo run -p patmos --features design -- --design main --screenshots target/design/main`
  writes 8 PNGs (2 states x 2 languages x 2 scales). Open each one: the main window fills the image,
  text is in the named language, the 0.75 images are 960x510 (times the display's pixels per point),
  and the `live` state shows slide 2 marked live. List what you saw under "Notes from implementation".
- The gallery still saves its PNGs with `scripts/gallery-screenshots.sh`.
- `scripts/check.sh` passes, also with `--features design` for clippy and tests (add that to the
  script if it is not covered).

## Notes from implementation
