#!/bin/bash
set -euo pipefail
: "${HOST_RUNTIME:?Use scripts/virtual.sh with this script}"
dir=target/mouse
mkdir -p "$dir"
pipe=$(mktemp -d)
mkfifo "$pipe/input"
exec 3<>"$pipe/input"
rm -rf "$pipe"
GDK_BACKEND=wayland target/drag-source "$PWD/target/fixtures/3840x2160.png" <&3 &
source=$!
MARCO_TRACE=1 target/release/marco 2>"$dir/log" &
viewer=$!
trap 'kill "$viewer" "$source" 2>/dev/null || true' EXIT
sleep .7
swaymsg '[title="^Marco fixture$"] floating enable, move position 0 0' >/dev/null
mouse(){
    echo "$*" >&3
    sleep .12
}
mouse set 110 110
mouse press button1
mouse set 180 130
mouse set 240 180
mouse set 500 320
mouse set 600 360
mouse release button1
sleep .6
swaymsg -t get_tree -r > "$dir/tree.json"
grep -q '3840x2160.png — Marco' "$dir/tree.json"
shot(){
    grim -g '300,180 600x400' "$dir/$1.png"
}
shot fit
mouse press button4

shot zoom
mouse press button1
mouse set 720 410
mouse release button1
shot pan
! cmp -s "$dir/fit.png" "$dir/zoom.png" || exit 1
! cmp -s "$dir/zoom.png" "$dir/pan.png" || exit 1
