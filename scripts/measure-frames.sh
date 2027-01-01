#!/usr/bin/env bash
# Frame times of the output's picture on this machine's graphics card. Opens no window.
# Needs ffmpeg and libmpv. Run it on an idle machine; refuses software rendering.
set -euo pipefail
cd "$(dirname "$0")/.."
unset LIBGL_ALWAYS_SOFTWARE
cargo test --release -p patmos frames_on_this_card -- --ignored --nocapture --exact app::measure::frames_on_this_card
