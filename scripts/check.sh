#!/usr/bin/env bash
# Run the checks: format, clippy, tests, and the GPU tests when there is a GPU. Linux CI runs this
# file. Waits for a run in another worktree. Usage: scripts/check.sh [--fix]
# PATMOS_SKIP_GPU=1 leaves the GPU tests out.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -z "${PATMOS_LOCK_HELD:-}" ]; then exec scripts/one-at-a-time.sh scripts/check.sh "$@"; fi
if [ "$(uname)" = Darwin ] && [ -d /opt/homebrew ]; then
  export PKG_CONFIG_PATH="/opt/homebrew/opt/libarchive/lib/pkgconfig:/opt/homebrew/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi
if [ "${1:-}" = --fix ]; then cargo fmt --all; else cargo fmt --all --check; fi
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
# The phone page's script, against a stand-in browser.
if command -v node >/dev/null; then
  node --test crates/patmos-remote/web/tests/*.test.js
else
  echo "Web tests skipped: no node"
fi
# The design harness is off by default. Clippy and the tests cover it too.
# `shots` is off by default as well, so the gallery example and the shared capture are linted here.
cargo clippy -p patmos-kit --all-targets --features shots -- -D warnings
cargo clippy -p patmos --all-targets --features design -- -D warnings
cargo test -p patmos --features design
# With Mesa's shader cache on, a slow compile shows only once.
if [ -z "${PATMOS_SKIP_GPU:-}" ] && { [ "$(uname)" = Darwin ] || compgen -G '/dev/dri/renderD*' >/dev/null; }; then
  MESA_SHADER_CACHE_DISABLE=true cargo test -p patmos-backdrop -- --ignored
else
  echo "GPU tests skipped"
fi
