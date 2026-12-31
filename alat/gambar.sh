#!/usr/bin/env bash
# Tambahkan animasi ke robot kucing dari skrip Lua, lalu ekspor spritesheet-nya.
#
#   alat/gambar.sh skrip.lua            coba dulu; hasilnya di folder sementara
#   alat/gambar.sh skrip.lua --simpan   timpa aset di assets/karakter/robot-kucing
#
# Butuh aseprite, jq, dan ImageMagick. Tidak membuka jendela.
set -euo pipefail
skrip=$(realpath "$1")
cd "$(dirname "$0")/.."
aset=assets/karakter/robot-kucing
hasil=$(mktemp -d)
{ cat alat/pustaka.lua "$skrip"; echo 'selesai()'; } > "$hasil/skrip.lua"
aseprite -b --script-param f="$PWD/$aset/sumber.aseprite" \
  --script-param o="$hasil/sumber.aseprite" --script "$hasil/skrip.lua"
[ -f "$hasil/sumber.aseprite" ] || { echo "skrip gagal" >&2; exit 1; }
aseprite -b "$hasil/sumber.aseprite" --sheet-type rows --sheet-columns 24 --merge-duplicates \
  --format json-array --list-tags --list-layers --list-slices \
  --sheet "$hasil/sprite.png" --data "$hasil/sprite.json" > /dev/null

aseprite -b --script-param f="$hasil/sumber.aseprite" --script-param o="$hasil/kepala.json" \
  --script alat/kepala.lua
[ -s "$hasil/kepala.json" ] || { echo "letak kepala gagal dibuat" >&2; exit 1; }

tag() { jq -c '.meta.frameTags[] | [.name, .from, .to]' "$1"; }
if tag "$aset/sprite.json" | grep -vxFf <(tag "$hasil/sprite.json"); then
  echo "rentang tag lama berubah" >&2
  exit 1
fi

# Pratinjau tag baru, satu baris tiap animasi.
baris=()
while read -r nama dari sampai; do
  kolom=()
  while read -r letak; do
    kolom+=("(" mpr:s -crop "$letak" +repage -bordercolor none -border 1 ")")
  done < <(jq -r --argjson a "$dari" --argjson b "$sampai" \
    '.frames[$a:$b + 1][].frame | "\(.w)x\(.h)+\(.x)+\(.y)"' "$hasil/sprite.json")
  baris+=("(" "${kolom[@]}" +append ")")
  echo "$nama"
done < <(tag "$hasil/sprite.json" | grep -vxFf <(tag "$aset/sprite.json") | jq -r '@tsv')
magick "$hasil/sprite.png" -write mpr:s +delete "${baris[@]}" -background '#46607a' \
  -append -flatten -filter point -resize 500% "$hasil/pratinjau.png"

if [ "${2-}" = --simpan ]; then
  cp "$hasil"/sumber.aseprite "$hasil"/sprite.png "$hasil"/sprite.json "$hasil"/kepala.json "$aset/"
  echo "disimpan ke $aset"
fi
echo "pratinjau: $hasil/pratinjau.png"
