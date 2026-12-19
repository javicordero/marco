#!/bin/bash
set -euo pipefail
bin="$HOME/.local/bin/marco"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
launcher="$apps/io.github.javicordero.marco.desktop"
icon="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/32x32/apps/io.github.javicordero.marco.png"
types=(image/png image/jpeg image/webp image/apng image/gif image/bmp image/tiff
       image/vnd.microsoft.icon image/x-portable-anymap image/x-portable-bitmap
       image/x-portable-graymap image/x-portable-pixmap)
case "${1:-install}" in
install|--register|--default)
    if [[ ${1:-} != --register ]]; then command -v xdg-mime >/dev/null; fi
    cd "$(dirname "$0")/.."
    mkdir -p "$(dirname "$bin")" "$apps"
    temp=$(mktemp "$apps/.marco-XXXXXX.desktop")
    trap 'rm -f "$temp"' EXIT
    python3 - "$bin" "${types[@]}" >"$temp" <<'PY'
import sys
exe = sys.argv[1]
if "\n" in exe or "\r" in exe:
    raise SystemExit("Unsupported path")
for char in '\\`"$':
    exe = exe.replace(char, '\\'+char)
exe = exe.replace('\\','\\\\').replace('%','%%')
print(f"""[Desktop Entry]
Type=Application
Name=Marco
GenericName=Image Viewer
GenericName[es]=Visor de imágenes
Comment=View local images
Comment[es]=Ver imágenes locales
Exec="{exe}" -- %f
Icon=io.github.javicordero.marco
Terminal=false
Categories=Graphics;Viewer;
MimeType={';'.join(sys.argv[2:])};
StartupNotify=true""")
PY
    desktop-file-validate "$temp"
    install -m755 target/release/marco "$bin"
    install -Dm644 assets/icon.png "$icon"
    mv -f "$temp" "$launcher"
    chmod 644 "$launcher"
    "$bin" --version
    ;;
uninstall)
    rm -f "$bin" "$launcher" "$icon"
    updates="$HOME/.local/bin/.marco-updates"
    if [[ -d "$updates" && ! -L "$updates" ]]; then
        for item in apply booted download error host.tmp instances manifest manifest.tmp manual next on-quit payload previous worker; do
            rm -f -- "$updates/$item"
        done
        rmdir --ignore-fail-on-non-empty -- "$updates"
    fi
    ;;
*) echo 'Usage: bash scripts/install.sh [install|--register|--default|uninstall]' >&2; exit 2 ;;
esac
update-desktop-database "$apps"
if [[ ${XDG_CURRENT_DESKTOP:-} == *KDE* ]] && command -v kbuildsycoca6 >/dev/null; then
    kbuildsycoca6 --noincremental
fi
if [[ ${1:-} != --register && ${1:-} != uninstall ]]; then
    # Arch packages qtpaths outside the default PATH; xdg-mime calls it on KDE.
    PATH="$PATH:/usr/lib/qt6/bin" xdg-mime default io.github.javicordero.marco.desktop "${types[@]}"
fi
