# Patmos

Live projection app in Rust (eframe/egui). Terms: [GLOSSARY.md](GLOSSARY.md).

- Run `scripts/check.sh` before every commit (it sets the macOS libarchive env). Run a bare `cargo test` through `scripts/one-at-a-time.sh`: two test runs on one machine hang each other.
- A crash (SIGSEGV, abort) in the checks is a bug: diagnose or ticket it before landing, even if a rerun passes.
- Land on `main` with `scripts/land.sh "<summary>"` from the branch's worktree. It refuses while CI on `main` is red.
- Clean up when a build is finished: once the branch has landed, delete that worktree's `target/` (each one takes 6–12 GB and filled the disk once). Keep the build while the work is not landed or something is running from it.
- Window or projection bug on Linux: `scripts/virtual-desktop.sh <binary>` runs a build under GNOME on a virtual screen.
- UI work follows [docs/design/plan.md](docs/design/plan.md): screens are designed in egui, each UI ticket lives in `docs/design/<NN-part>/tickets/` with reference PNGs, and is done only when the built view's screenshots were compared with them.
- Read [docs/ui-guidelines.md](docs/ui-guidelines.md) before touching any UI. Widgets live in the `patmos-kit` crate (`crates/patmos-kit/`; gallery: `cargo run -p patmos-kit --example gallery --features shots`); screens use them and never stock egui buttons, modals or combo boxes.
- Read [docs/speed.md](docs/speed.md) before a change that plays media, copies files, or paints the output.
- Still rule: a widget's rectangle never depends on its state or content. Only colours animate.
- Standards for review: [CODING_STANDARDS.md](CODING_STANDARDS.md).
- Other local tickets are in `.scratch/` (git-ignored, main checkout only). From a worktree, mark one done with `scripts/ticket-done.sh <folder>/<number>`.
- Work in a worktree on a branch; commit messages end with the Co-Authored-By trailer the session gives. `scripts/worktree-prune.sh` removes finished worktrees.
