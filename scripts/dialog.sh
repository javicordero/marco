#!/bin/bash
set -eu
: "${HOST_RUNTIME:?Run inside scripts/virtual.sh}"
export QT_QPA_PLATFORM=wayland XDG_SESSION_TYPE=wayland XDG_CURRENT_DESKTOP=KDE
export XDG_CONFIG_HOME="$PWD/target/dialog-config" XDG_DATA_HOME="$PWD/target/dialog-data"
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME"
wtype -s 850 -M ctrl -k o -m ctrl -s 2000 "$PWD/target/fixtures/3840x2160.png" -s 400 -k Return -s 1300 -M ctrl -k q -m ctrl -s 100 &
MARCO_TRACE=1 MARCO_LANG=es timeout 7 target/release/marco 2>target/dlog &
pid=$!
sleep 2.5
swaymsg -t get_tree -r >target/dialog.json
sleep 1.6
swaymsg -t get_tree -r >target/done.json
wait "$pid"
grep -q '3840x2160.png — Marco' target/done.json
