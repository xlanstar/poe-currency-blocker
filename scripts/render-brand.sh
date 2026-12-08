#!/usr/bin/env bash
# Renders raster brand assets from the SVG sources (see docs/brand.md).
# Requires python3, rsvg-convert, ImageMagick and iconutil (macOS).
set -euo pipefail
cd "$(dirname "$0")/.."

icons=crates/pcb-app/resources/icons
iconset=$(mktemp -d)/icon.iconset
mkdir -p "$iconset"

png() { rsvg-convert -w "$1" -h "$1" "$icons/icon.svg" -o "$2"; }

png 32 "$icons/32x32.png"
png 128 "$icons/128x128.png"
png 256 "$icons/128x128@2x.png"

for size in 16 32 128 256 512; do
  png "$size" "$iconset/icon_${size}x${size}.png"
  png $((size * 2)) "$iconset/icon_${size}x${size}@2x.png"
done
iconutil -c icns "$iconset" -o "$icons/icon.icns"
magick "$iconset"/icon_{16x16,32x32,32x32@2x,128x128,256x256}.png "$icons/icon.ico"

for board in overview hero; do
  python3 "scripts/brand-$board.py"
  rsvg-convert -z 2 "docs/brand/$board.svg" | magick - -quality 85 "docs/brand/$board.webp"
done
