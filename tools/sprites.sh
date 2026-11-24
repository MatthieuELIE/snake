#!/usr/bin/env bash
# Turn each text grid of assets/src/ into a PNG of assets/, one pixel per character.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
src="$root/assets/src"
out="$root/assets"

xpm() {
  local grid="$1"
  local width height colours
  width="$(head -n 1 "$grid" | tr -d '\n' | wc -c | tr -d ' ')"
  height="$(wc -l <"$grid" | tr -d ' ')"
  colours="$(($(wc -l <"$src/palette.txt") + 1))"

  echo '/* XPM */'
  echo 'static char *sprite[] = {'
  echo "\"$width $height $colours 1\","
  echo '". c None",'
  awk '{ printf "\"%s c %s\",\n", $1, $2 }' "$src/palette.txt"
  awk '{ printf "\"%s\",\n", $0 }' "$grid"
  echo '};'
}

for grid in "$src"/*.txt; do
  name="$(basename "$grid" .txt)"
  if [ "$name" = palette ]; then
    continue
  fi

  xpm "$grid" | magick xpm:- -strip -define png:exclude-chunks=date,time "PNG32:$out/$name.png"
done
