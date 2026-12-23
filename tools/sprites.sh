#!/usr/bin/env bash
# Draw assets/src/snake.px.js with pxl into assets/, one strip of 32x32 frames per sprite.
set -euo pipefail

pxl="${PXL:?set PXL to the path of bin/pxl.js, from https://github.com/uilianks/pxl}"
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$(mktemp -d)"
trap 'rm -r "$out"' EXIT

node "$pxl" build "$root/assets/src/snake.px.js" --out "$out" --no-preview

for strip in "$out"/anims/*.png; do
  magick "$strip" -strip -define png:exclude-chunks=date,time "PNG32:$root/assets/$(basename "$strip")"
done
