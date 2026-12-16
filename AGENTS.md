# Patmos

Live projection app in Rust (eframe/egui). Terms: [GLOSSARY.md](GLOSSARY.md).

- Run `scripts/check.sh` before every commit (fmt, clippy, test; sets the macOS libarchive env).
- UI work follows [docs/design/plan.md](docs/design/plan.md): screens are designed in egui, each UI ticket lives in `docs/design/<NN-part>/tickets/` with reference PNGs, and is done only when the built view's screenshots were compared with them.
- Read [docs/ui-guidelines.md](docs/ui-guidelines.md) before touching any UI. Widgets live in the `patmos-kit` crate (`crates/patmos-kit/`; gallery: `cargo run -p patmos-kit --example gallery --features shots`); screens use them and never stock egui buttons, modals or combo boxes.
- Still rule: a widget's rectangle never depends on its state or content. Only colours animate.
- Standards for review: [CODING_STANDARDS.md](CODING_STANDARDS.md).
- Other local tickets are in `.scratch/` (git-ignored, main checkout only). From a worktree, mark one done with `scripts/ticket-done.sh <number>`.
- Work in a worktree on a branch; commit messages end with the Co-Authored-By trailer the session gives.
