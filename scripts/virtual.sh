#!/bin/bash
# Real native windows on an isolated Wayland output, with a private input seat.
set -eu
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cat >"$work/config" <<EOF
output * mode 1920x1080@60Hz scale 1.25
xwayland disable
swaybg_command -
default_border none
for_window [app_id="io.github.javicordero.marco"] floating enable
exec $work/session
EOF
cat >"$work/session" <<'EOF'
#!/bin/bash
dir=$(dirname "$0")
export WAYLAND_DISPLAY="$XDG_RUNTIME_DIR/$WAYLAND_DISPLAY" XDG_RUNTIME_DIR="$HOST_RUNTIME"
trap 'echo $? >"$dir/status"; swaymsg -q exit 2>/dev/null' EXIT
EOF
printf '%q ' "$@" >>"$work/session"
chmod +x "$work/session"
unset DISPLAY WAYLAND_DISPLAY SWAYSOCK
export HOST_BUS="$DBUS_SESSION_BUS_ADDRESS"
export HOST_RUNTIME="$XDG_RUNTIME_DIR"
export XDG_RUNTIME_DIR="$work"
WLR_BACKENDS=headless WLR_RENDERER=${WLR_RENDERER:-gles2} WLR_LIBINPUT_NO_DEVICES=1 sway -c "$work/config"
exit "$(cat "$work/status")"
