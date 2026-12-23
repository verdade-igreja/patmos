# Contributing

Thanks for looking at Patmos. Bug reports, small fixes and translations are welcome. For a larger
change, open an issue first so we can agree on the direction: the project keeps a short list of
features on purpose.

## Build

See the README. You need Rust (the version in `rust-toolchain.toml`) and libmpv.

## Before you open a pull request

These three must pass; CI runs them on Windows, Linux and macOS:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

- Keep a change small and focused, and add a test for new behavior.
- Terms (Slide, Section, Run order, and so on) are defined in [GLOSSARY.md](GLOSSARY.md). Use them.
- User-facing strings live in `crates/patmos/i18n/*.ftl`, in pt-BR and English.
- Code and docs are in English.
- `scripts/check.sh` runs the three checks above, the same for the optional features, and the GPU tests.
- Interface changes follow [docs/ui-guidelines.md](docs/ui-guidelines.md): use the `patmos-kit` components (`crates/patmos-kit/`), tokens and sheet sizes it describes.

## License

By contributing you agree that your work is licensed under GPL-3.0-or-later, like the rest of the
project.
