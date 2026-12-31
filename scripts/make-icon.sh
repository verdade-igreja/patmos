#!/usr/bin/env bash
# Builds the Patmos icon PNGs and patmos.ico from crates/patmos/assets/icon/patmos.svg.
# Prefers rsvg-convert, then ImageMagick (`magick` or `convert`). The .ico needs ImageMagick.
# Sizes below 32 px omit the rays (the group id="rays") so the mark stays legible.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
dir="$root/crates/patmos/assets/icon"
svg="$dir/patmos.svg"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

if [[ ! -f $svg ]]; then
  echo "make-icon.sh: missing $svg" >&2
  exit 1
fi

render() { # source size dest
  local src=$1 size=$2 dest=$3
  if command -v rsvg-convert >/dev/null 2>&1; then
    rsvg-convert -w "$size" -h "$size" "$src" -o "$dest"
  elif command -v magick >/dev/null 2>&1; then
    magick -background none -density 1024 "$src" -resize "${size}x${size}" "$dest"
  elif command -v convert >/dev/null 2>&1; then
    convert -background none -density 1024 "$src" -resize "${size}x${size}" "$dest"
  else
    echo "make-icon.sh: install rsvg-convert or ImageMagick" >&2
    exit 1
  fi
}

sed '/id="rays"/d' "$svg" >"$tmp/patmos-small.svg"

sizes=(16 24 32 48 64 128 256)
pngs=()
for size in "${sizes[@]}"; do
  dest="$dir/patmos-${size}.png"
  if ((size < 32)); then
    render "$tmp/patmos-small.svg" "$size" "$dest"
  else
    render "$svg" "$size" "$dest"
  fi
  pngs+=("$dest")
done

if command -v magick >/dev/null 2>&1; then
  magick "${pngs[@]}" "$dir/patmos.ico"
elif command -v convert >/dev/null 2>&1; then
  convert "${pngs[@]}" "$dir/patmos.ico"
else
  echo "make-icon.sh: ImageMagick is required to write patmos.ico" >&2
  exit 1
fi

# The installer's pictures: the mark on the icon's night blue. Inno Setup takes the one nearest the
# screen's scale, so each comes at 100 % and 200 %. BMP, which every Inno Setup 6 reads.
im=$(command -v magick || command -v convert)
installer="$root/installer"
for scale in 1 2; do
  render "$svg" $((128 * scale)) "$tmp/mark.png"
  "$im" -size "$((164 * scale))x$((314 * scale))" gradient:'#0b1630-#1d3461' "$tmp/mark.png" \
    -gravity center -composite -alpha off BMP3:"$installer/wizard-$scale.bmp"
  render "$svg" $((55 * scale)) "$tmp/small.png"
  "$im" "$tmp/small.png" -background white -alpha remove -alpha off \
    BMP3:"$installer/wizard-small-$scale.bmp"
done

echo "wrote ${pngs[*]}, $dir/patmos.ico and the installer pictures"
