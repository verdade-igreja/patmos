#!/usr/bin/env bash
# A long service in minutes: what Patmos holds (memory, threads, open files) must level off.
# Opens no window. Linux with a graphics card, ffmpeg and libmpv. SOAK_ROUNDS=600 by default.
set -euo pipefail
cd "$(dirname "$0")/.."
unset LIBGL_ALWAYS_SOFTWARE
cargo test --release -p patmos a_long_service -- --ignored --nocapture --exact app::measure::a_long_service
cargo test --release -p patmos-remote many_phones -- --ignored --nocapture
