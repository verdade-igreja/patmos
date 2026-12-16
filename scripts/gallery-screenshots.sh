#!/usr/bin/env bash
# Saves a PNG of every kit gallery page at both scales, in both languages, for visual review.
# Usage: scripts/gallery-screenshots.sh [folder]   (default: target/gallery)
# Opens the gallery window briefly for each language; do not touch it while it runs.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ "$(uname)" = Darwin ] && [ -d /opt/homebrew ]; then
  export PKG_CONFIG_PATH="/opt/homebrew/opt/libarchive/lib/pkgconfig:/opt/homebrew/lib/pkgconfig${PKG_CONFIG_PATH:+:$PKG_CONFIG_PATH}"
fi
dir="${1:-target/gallery}"
for lang in pt-br en; do
  cargo run -q -p patmos-kit --example gallery --features shots -- --lang "$lang" --screenshots "$dir"
done
echo "Screenshots in $dir"
