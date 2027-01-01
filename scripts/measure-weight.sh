#!/usr/bin/env bash
# How heavy Patmos is: time to the window, memory and processor use while idle, program size.
# Runs a release build on a virtual screen with an empty data folder: software rendering, so the
# times and the memory are higher than on a real card. Linux; needs Xvfb and xdotool.
# Usage: scripts/measure-weight.sh <release binary>
set -euo pipefail
[ $# = 1 ] && [ -x "$1" ] || { echo "usage: $0 <release binary>" >&2; exit 2; }
binary=$(realpath "$1")
box=$(mktemp -d)
app=""
screen=""
cleanup() {
  [ -z "$app" ] || kill "$app" 2>/dev/null || true
  [ -z "$screen" ] || kill "$screen" 2>/dev/null || true
  wait 2>/dev/null || true
  rm -rf "$box"
}
trap cleanup EXIT

exec 3>"$box/display"
Xvfb -displayfd 3 -screen 0 1920x1080x24 >/dev/null 2>&1 &
screen=$!
for _ in $(seq 100); do [ -s "$box/display" ] && break; sleep 0.1; done
export DISPLAY=":$(cat "$box/display")"
unset WAYLAND_DISPLAY
mkdir -p "$box/home" "$box/data"

over=""
ticks() { awk '{print $14 + $15}' "/proc/$app/stat"; }
run() {
  local since now
  since=$(date +%s%N)
  HOME="$box/home" "$binary" --data-dir "$box/data" --windowed --no-update-check >"$box/log" 2>&1 &
  app=$!
  until xdotool search --onlyvisible --name '^Patmos$' >/dev/null 2>&1; do
    kill -0 "$app" 2>/dev/null || { cat "$box/log" >&2; exit 1; }
    sleep 0.05
  done
  now=$(date +%s%N)
  local ms=$(((now - since) / 1000000))
  echo "$1: window after $ms ms"
  [ "$ms" -le 1000 ] || over="$over window"
  sleep 30
  local before after
  before=$(ticks)
  sleep 20
  after=$(ticks)
  local memory busy
  memory=$(awk '/^VmRSS:/ {print int($2 / 1024)}' "/proc/$app/status")
  busy=$(((after - before) * 100 / (20 * $(getconf CLK_TCK))))
  echo "$1: idle $memory MB, $busy% of one processor thread"
  [ "$memory" -le 450 ] || over="$over memory"
  [ "$busy" -le 20 ] || over="$over processor"
  kill "$app"
  wait "$app" 2>/dev/null || true
  app=""
}
run "first start"
run "next start"

strip -o "$box/stripped" "$binary"
size=$(($(stat -c %s "$box/stripped") / 1000000))
echo "program without debug lines: $size MB"
[ "$size" -le 55 ] || over="$over size"
[ -z "$over" ] || { echo "over the limits of ticket 17/04:$over" >&2; exit 1; }
