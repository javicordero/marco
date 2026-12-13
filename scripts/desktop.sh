#!/bin/bash
set -euo pipefail
: "${HOST_RUNTIME:?Use scripts/virtual.sh with this script}"
launcher="${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.github.javicordero.marco.desktop"
desktop-file-validate "$launcher"
dir="$PWD/target/open with"
mkdir -p "$dir"
cp "${CAPTURE:-../capturador/docs/capturas/actual/panel-lote-oscuro.png}" "$dir/Captura 2.png"
cp target/fixtures/3840x2160.png "$dir/Captura 10.png"
wtype -s 800 -k 1 -s 500 -k Right -s 850 -k Left -s 900 -M ctrl -k q -m ctrl -s 100 &
keyboard=$!
gio launch "$launcher" "$dir/Captura 2.png"
sleep 1
swaymsg -t get_tree -r > "$dir/first.json"
grep -q 'Captura 2.png — Marco' "$dir/first.json"
sleep .85
swaymsg -t get_tree -r > "$dir/next.json"
grep -q 'Captura 10.png — Marco' "$dir/next.json"
sleep .8
swaymsg -t get_tree -r > "$dir/back.json"
grep -q 'Captura 2.png — Marco' "$dir/back.json"
wait "$keyboard"
swaymsg -t get_tree -r > "$dir/closed.json"
! grep -q 'io.github.javicordero.marco' "$dir/closed.json" || exit 1
