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
