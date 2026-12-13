#!/bin/bash
# Run only under a private D-Bus session in scripts/virtual.sh.
set -euo pipefail
: "${HOST_RUNTIME:?Use scripts/virtual.sh with this script}"
[[ $DBUS_SESSION_BUS_ADDRESS != "$HOST_BUS" ]] || exit 2
dir="$PWD/target/theme"
export HOME="$dir/home" XDG_CONFIG_HOME="$dir/config" XDG_DATA_HOME="$dir/data"
export XDG_CACHE_HOME="$dir/cache" QT_QPA_PLATFORM=wayland XDG_SESSION_TYPE=wayland XDG_CURRENT_DESKTOP=KDE
mkdir -p "$HOME" "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_CACHE_HOME"
dbus-update-activation-environment HOME XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME
plasma-apply-colorscheme BreezeLight
MARCO_THEME=system MARCO_LANG=en target/release/marco &
viewer=$!
trap 'kill "$viewer" 2>/dev/null || true' EXIT
sleep 1
grim -g '288,112 960x640' "$dir/light.png"
plasma-apply-colorscheme BreezeDark
sleep 1
grim -g '288,112 960x640' "$dir/dark.png"
! cmp -s "$dir/light.png" "$dir/dark.png" || exit 1
