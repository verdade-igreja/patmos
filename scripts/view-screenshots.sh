#!/usr/bin/env bash
# Saves a PNG of every state, language and scale of a design screen, for visual review.
# Usage: scripts/view-screenshots.sh <screen|all> [folder] [--compare <reference-folder>]
# Default folder: target/design/<screen>. `all` writes each registered screen to <folder>/<screen>
# (default folder: target/design). --compare prints "<new> <reference>" for each reference PNG
# that has a new file of the same name, or "missing: <name>". It does not compare pixels.
# On a Mac it draws without a window (--no-window). On Linux the design window opens briefly for
# each screen; do not touch it while it runs, or run the script under xvfb-run.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ "$(uname)" = Darwin ] && [ -d /opt/homebrew ]; then
  export PKG_CONFIG_PATH="/opt/homebrew/opt/libarchive/lib/pkgconfig:/opt/homebrew/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi

usage() {
  echo "usage: scripts/view-screenshots.sh <screen|all> [folder] [--compare <reference-folder>]" >&2
  exit 1
}

[ $# -ge 1 ] || usage
screen=$1
shift
folder=""
compare=""
while [ $# -gt 0 ]; do
  case $1 in
    --compare)
      [ $# -ge 2 ] || usage
      [ -n "$2" ] || usage
      [ -z "$compare" ] || usage
      compare=$2
      shift 2
      ;;
    -*)
      echo "unknown option: $1" >&2
      exit 1
      ;;
    *)
      [ -z "$folder" ] || usage
      folder=$1
      shift
      ;;
  esac
done

no_window=""
if [ "$(uname)" = Darwin ]; then no_window=--no-window; fi

# Output folders this run wrote. Compared once, after every screen is saved.
written=""

shot() {
  local name=$1
  local dir=$2
  mkdir -p "$dir"
  # The caller may be reading screen names on stdin.
  cargo run -q -p patmos --features design -- --design "$name" --screenshots "$dir" $no_window </dev/null
  echo "Screenshots in $dir"
  written="$written$dir"$'\n'
}

pair() {
  local path name dir found
  if [ ! -d "$compare" ]; then
    echo "no reference folder: $compare" >&2
    exit 1
  fi
  while IFS= read -r path; do
    [ -n "$path" ] || continue
    name=${path##*/}
    found=""
    while IFS= read -r dir; do
      [ -n "$dir" ] || continue
      if [ -f "$dir/$name" ]; then
        printf '%s %s\n' "$dir/$name" "$path"
        found=1
        break
      fi
    done <<EOF
$written
EOF
    if [ -z "$found" ]; then
      printf 'missing: %s\n' "$name"
    fi
  done < <(find "$compare" -maxdepth 1 -type f -name '*.png' -print | LC_ALL=C sort)
}

if [ "$screen" = all ]; then
  base=${folder:-target/design}
  screens=$(cargo run -q -p patmos --features design -- --design-list)
  if [ -z "$screens" ]; then
    echo "no design screens" >&2
    exit 1
  fi
  while IFS= read -r name; do
    [ -n "$name" ] || continue
    shot "$name" "$base/$name"
  done <<EOF
$screens
EOF
else
  shot "$screen" "${folder:-target/design/$screen}"
fi

if [ -n "$compare" ]; then
  pair
fi
