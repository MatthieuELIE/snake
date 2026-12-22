#!/usr/bin/env bash
# Draw assets/src/snake.px.js with pxl and keep one still frame of each sprite in assets/.
set -euo pipefail

pxl="${PXL:?set PXL to the path of bin/pxl.js, from https://github.com/uilianks/pxl}"
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$(mktemp -d)"
trap 'rm -r "$out"' EXIT

node "$pxl" build "$root/assets/src/snake.px.js" --out "$out" --no-preview

for strip in "$out"/anims/*.png; do
  magick "$strip" -crop 32x32+160+0 +repage -strip -define png:exclude-chunks=date,time "PNG32:$root/assets/$(basename "$strip")"
done
