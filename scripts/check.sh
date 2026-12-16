#!/usr/bin/env bash
# Run the three checks CI runs. Usage: scripts/check.sh [--fix]
set -euo pipefail
cd "$(dirname "$0")/.."
if [ "$(uname)" = Darwin ] && [ -d /opt/homebrew ]; then
  export PKG_CONFIG_PATH="/opt/homebrew/opt/libarchive/lib/pkgconfig:/opt/homebrew/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi
if [ "${1:-}" = --fix ]; then cargo fmt --all; else cargo fmt --all --check; fi
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# The design harness is off by default. Clippy and the tests cover it too.
# `shots` is off by default as well, so the gallery example and the shared capture are linted here.
cargo clippy -p patmos-kit --all-targets --features shots -- -D warnings
cargo clippy -p patmos --all-targets --features design -- -D warnings
cargo test -p patmos --features design
