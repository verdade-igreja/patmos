#!/usr/bin/env bash
# Run a Patmos build under GNOME (X11) on a virtual 1920x1080 screen, for window and projection
# bugs. Prints each window's place, size and state, and saves a screenshot and the logs. It has its own HOME and
# an empty data folder, so it never touches the real library. Software rendering: it proves window
# behaviour, not speed. Linux only.
# Usage: scripts/virtual-desktop.sh <patmos binary> [folder] [-- patmos options]
# Default folder: target/virtual-desktop. Default options: --output-monitor 0
set -euo pipefail
usage() { echo "usage: $0 <patmos binary> [folder] [-- patmos options]" >&2; exit 2; }
[ $# -ge 1 ] || usage
binary=$(realpath "$1"); shift
[ -x "$binary" ] || { echo "not a program: $binary" >&2; exit 1; }
out="$(cd "$(dirname "$0")/.." && pwd)/target/virtual-desktop"
if [ $# -gt 0 ] && [ "$1" != -- ]; then out=$1; shift; fi
if [ $# -gt 0 ]; then [ "$1" = -- ] || usage; shift; fi
[ $# -gt 0 ] || set -- --output-monitor 0
for tool in Xvfb gnome-shell dbus-run-session wmctrl xprop import; do
  command -v "$tool" >/dev/null || { echo "missing: $tool" >&2; exit 1; }
done
mkdir -p "$out"
out=$(cd "$out" && pwd)

box=$(mktemp -d)
mkdir -p "$box/home" "$box/data"
mkdir -m 700 "$box/run"
screen=""
cleanup() {
  if [ -n "$screen" ]; then kill "$screen" 2>/dev/null || true; wait "$screen" 2>/dev/null || true; fi
  rm -rf "$box" 2>/dev/null || true
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Xvfb picks a free display and writes its number.
Xvfb -displayfd 3 -screen 0 1920x1080x24 +extension GLX 3>"$box/display" >/dev/null 2>&1 &
screen=$!
for _ in $(seq 50); do [ -s "$box/display" ] && break; sleep 0.1; done
[ -s "$box/display" ] || { echo "Xvfb did not start" >&2; exit 1; }

export DISPLAY=":$(cat "$box/display")" HOME="$box/home" XDG_RUNTIME_DIR="$box/run" LIBGL_ALWAYS_SOFTWARE=1
export OUT="$out" DATA="$box/data"
unset WAYLAND_DISPLAY XAUTHORITY XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME XDG_STATE_HOME DBUS_SESSION_BUS_ADDRESS
timeout --kill-after=5 90 dbus-run-session -- bash -s "$binary" "$@" 2>"$OUT/session.log" <<'INNER'
binary=$1; shift
gnome-shell --x11 >"$OUT/gnome-shell.log" 2>&1 &
shell=$!
for _ in $(seq 60); do wmctrl -m >/dev/null 2>&1 && break; sleep 0.5; done
sleep 3
"$binary" --no-update-check --data-dir "$DATA" "$@" >"$OUT/patmos.log" 2>&1 &
app=$!
for _ in $(seq 40); do [ -n "$(wmctrl -l 2>/dev/null)" ] && break; sleep 0.5; done
sleep 6
code=0
if kill -0 "$app" 2>/dev/null; then
  wmctrl -lG
  for window in $(wmctrl -l | cut -d' ' -f1); do
    echo "--- $window"
    xprop -id "$window" WM_NAME _NET_WM_STATE WM_NORMAL_HINTS
  done
  import -window root "$OUT/screen.png" && echo "screenshot: $OUT/screen.png"
else
  echo "Patmos stopped:"; tail -20 "$OUT/patmos.log"; code=1
fi
kill "$app" "$shell" 2>/dev/null
wait "$app" "$shell" 2>/dev/null
exit $code
INNER
