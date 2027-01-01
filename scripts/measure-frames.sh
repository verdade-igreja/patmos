#!/usr/bin/env bash
# Frame times of the output's picture on this machine's graphics card. Opens no window.
# `scripts/measure-frames.sh jobs` times the window thread while 200 pictures are imported instead.
# `scripts/measure-frames.sh window` times one frame of the operator window.
# Needs ffmpeg and libmpv. Run it on an idle machine; refuses software rendering.
set -euo pipefail
cd "$(dirname "$0")/.."
unset LIBGL_ALWAYS_SOFTWARE
test=frames_on_this_card
[ "${1:-}" = jobs ] && test=the_window_while_a_folder_comes_in
[ "${1:-}" = window ] && test=the_operator_window_for_one_video_frame
cargo test --release -p patmos "$test" -- --ignored --nocapture --exact "app::measure::$test"
