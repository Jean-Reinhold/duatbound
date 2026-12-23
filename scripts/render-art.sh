#!/usr/bin/env bash
# Renders the drawings of the game as pictures for the pages in docs.
# Needs rsvg-convert (librsvg) and magick (ImageMagick 7).
set -euo pipefail
cd "$(dirname "$0")/.."

media=docs/media
webp=(-quality 90 -define webp:method=6)

# render <folder> <height in pixels>
render() {
  local folder=$1 height=$2 file name frames
  mkdir -p "$media/$folder"
  for file in "assets/sprites/$folder"/*.svg; do
    name=$(basename "$file" .svg)
    # "@2" marks two frames side by side. The first one is enough here.
    frames=1
    [[ $name == *@* ]] && frames=${name##*@}
    rsvg-convert --height "$height" "$file" |
      magick - -crop "$((100 / frames))%x100%+0+0" +repage "${webp[@]}" "$media/$folder/${name%@*}.webp"
  done
}

# poster <file> <columns> <picture>...: every picture on its own lit tile
poster() {
  local file=$1 columns=$2 picture
  shift 2
  local tiles=()
  for picture in "$@"; do
    tiles+=("(" -size 300x300 "radial-gradient:#54427f-#1b1636"
      "(" "$picture" -resize 252x252 ")" -gravity center -composite ")")
  done
  magick montage "${tiles[@]}" -tile "${columns}x" -geometry +6+6 -background "#0d0b1f" "${webp[@]}" "$file"
}

render heroes 192
render weapons 120
render foes 168
render bosses 440
# Parts of the body of Apep, not pictures of their own.
rm "$media"/bosses/apep_{coil,tail}.webp

# In the order of the hours.
poster "$media/bosses.webp" 6 "$media"/bosses/{gate_baboon,red_hippo,double,walking_serpent,colossus,black_sun,khamsin,scorpion_queen,last_oarsman,drowned,pit_keeper,apep_head}.webp
poster "$media/mummies.webp" 5 "$media"/heroes/{ankhu,merit,senbi,ipy,nefru,hori,djau,henut,kawit,nameless}.webp
