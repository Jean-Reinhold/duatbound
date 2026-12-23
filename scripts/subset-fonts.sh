#!/usr/bin/env bash
# Rebuilds the font subsets in assets/fonts from the Google Fonts sources.
#
# Run it after a new hieroglyph appears in the code. It needs curl and uv.
# The hieroglyph subset holds exactly the signs that the sources name.
set -euo pipefail
cd "$(dirname "$0")/.."

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
source=https://raw.githubusercontent.com/google/fonts/main/ofl
out=assets/fonts

fetch() { curl --fail --silent --show-error --location --output "$work/$1" "$source/$2"; }
fonttools() { uvx --quiet --from 'fonttools[woff]==4.60.1' fonttools "$@"; }

fetch cairo.ttf 'cairo/Cairo%5Bslnt%2Cwght%5D.ttf'
fetch messiri.ttf 'elmessiri/ElMessiri%5Bwght%5D.ttf'
fetch hieroglyphs.ttf 'notosansegyptianhieroglyphs/NotoSansEgyptianHieroglyphs-Regular.ttf'
fetch OFL-Cairo.txt cairo/OFL.txt
fetch OFL-ElMessiri.txt elmessiri/OFL.txt
fetch OFL-NotoSansEgyptianHieroglyphs.txt notosansegyptianhieroglyphs/OFL.txt
cp "$work"/OFL-*.txt "$out"

fonttools varLib.instancer "$work/cairo.ttf" slnt=0 wght=400:900 --output "$work/cairo-w.ttf"
fonttools varLib.instancer "$work/messiri.ttf" wght=500:700 --output "$work/messiri-w.ttf"

latin='U+0020-007E,U+00A0,U+00B7,U+00D7,U+2013,U+2018,U+2019,U+201C,U+201D,U+2026,U+2190-2193,U+2212'
for name in cairo messiri; do
  fonttools subset "$work/$name-w.ttf" --unicodes="$latin" --layout-features='kern,liga,mark,mkmk,tnum,lnum' \
    --flavor=woff2 --output-file="$out/$name.woff2"
done

# The atlas builder draws the damage numbers from a plain file.
fonttools varLib.instancer "$work/cairo-w.ttf" wght=900 --output "$work/cairo-black.ttf"
fonttools subset "$work/cairo-black.ttf" --text='0123456789+-!' --output-file="$out/numbers.ttf"

signs=$(grep -rhoE "\\\\u\{1[0-9A-Fa-f]{4}\}|&#x1[0-9A-Fa-f]{4};" crates web --include='*.rs' --include='*.html' --include='*.css' |
  grep -oE '1[0-9A-Fa-f]{4}' | sort -u | sed 's/^/U+/' | paste -sd, -)
fonttools subset "$work/hieroglyphs.ttf" --unicodes="$signs" --flavor=woff2 \
  --output-file="$out/hieroglyphs.woff2"
fonttools subset "$work/hieroglyphs.ttf" --unicodes="$signs" --output-file="$out/hieroglyphs.ttf"

ls -l "$out"
