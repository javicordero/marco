#!/bin/sh
# Builds the portable Marco tarball (.tar.gz) on Linux.
#
# Layout of Marco-<version>-<uname -m>.tar.gz:
#   marco         release binary
#   install.sh    per-user install into ~/.local (no root)
#   README.txt
#   usr/share/... desktop entry, hicolor icons, AppStream metadata, docs
#
# Usage:
#   packaging/linux/build-tarball.sh
#   packaging/linux/build-tarball.sh --skip-build
#   packaging/linux/build-tarball.sh --binary path/to/marco
#   packaging/linux/build-tarball.sh --output dir
#
# Linux-only for the real binary; the archive layout can be staged anywhere.

set -eu

LINUX_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
. "$LINUX_DIR/common.sh"

usage() {
    awk 'NR > 1 && /^#/ { sub(/^# ?/, ""); print; next } NR > 1 { exit }' "$0"
}

OUTPUT_DIR=$LINUX_DIR/out
BINARY=
SKIP_BUILD=0

while [ $# -gt 0 ]; do
    case $1 in
        --binary)
            [ $# -ge 2 ] || die "--binary needs a path"
            BINARY=$2
            shift 2
            ;;
        --output)
            [ $# -ge 2 ] || die "--output needs a directory"
            OUTPUT_DIR=$2
            shift 2
            ;;
        --skip-build)
            SKIP_BUILD=1
            shift
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        *) die "unknown option: $1 (see --help)" ;;
    esac
done

VERSION=$(app_version)
MACHINE=$(uname -m)
TARGET_DIR=${CARGO_TARGET_DIR:-$REPO_ROOT/target}
if [ -z "$BINARY" ]; then
    BINARY=$TARGET_DIR/release/$APP_NAME
    if [ "$SKIP_BUILD" -eq 0 ]; then
        note "Building $APP_NAME $VERSION: cargo build --release --locked"
        (cd "$REPO_ROOT" && cargo build --release --locked)
    elif [ ! -f "$BINARY" ]; then
        die "--skip-build: $BINARY does not exist"
    fi
fi
[ -f "$BINARY" ] || die "binary not found: $BINARY"
check_elf "$BINARY"

mkdir -p "$OUTPUT_DIR"
STAGE=$(mktemp -d "${TMPDIR:-/tmp}/marco-tarball.XXXXXX")
trap 'rm -rf "$STAGE"' EXIT INT TERM HUP
NAME=Marco-${VERSION}-${MACHINE}
ROOT=$STAGE/$NAME

install -Dm755 "$BINARY" "$ROOT/$APP_NAME"
install_metadata "$ROOT"
install_docs "$ROOT"

cat > "$ROOT/install.sh" <<'INSTALL'
#!/bin/sh
# Installs Marco for the current user under ${PREFIX:-$HOME/.local}.
# Usage:
#   install.sh              install and set Marco as the default image viewer
#   install.sh --register   install without overriding explicit choices
#   install.sh uninstall    remove the binary, launcher and icons
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
prefix=${PREFIX:-$HOME/.local}
app_id=io.github.javicordero.marco
desktop_name=$prefix/share/applications/$app_id.desktop

refresh_caches() {
    if command -v update-desktop-database >/dev/null 2>&1; then
        update-desktop-database -q "$prefix/share/applications" 2>/dev/null || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -t "$prefix/share/icons/hicolor" 2>/dev/null || true
    fi
    case ${XDG_CURRENT_DESKTOP:-} in
        *KDE*)
            if command -v kbuildsycoca6 >/dev/null 2>&1; then
                kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
            fi
            ;;
    esac
}

case "${1:-install}" in
    uninstall)
        rm -f "$prefix/bin/marco" "$desktop_name" \
            "$prefix/share/icons/hicolor/scalable/apps/$app_id.svg"
        for icon in "$prefix"/share/icons/hicolor/*/apps/"$app_id".png; do
            [ -f "$icon" ] && rm -f "$icon"
        done
        updates="$prefix/bin/.marco-updates"
        if [ -d "$updates" ] && [ ! -L "$updates" ]; then
            for item in apply booted download error host.tmp instances \
                manifest manifest.tmp manual next on-quit payload previous worker; do
                rm -f -- "$updates/$item"
            done
            rmdir --ignore-fail-on-non-empty -- "$updates" 2>/dev/null || true
        fi
        refresh_caches
        printf 'Removed Marco from %s\n' "$prefix"
        exit 0
        ;;
    install | --register | --default) ;;
    *)
        printf 'Usage: %s [install|--register|--default|uninstall]\n' "$0" >&2
        exit 2
        ;;
esac

install -Dm755 "$here/marco" "$prefix/bin/marco"
cp -R "$here/usr/." "$prefix/"
# xdg-desktop-portal resolves the desktop entry while registering the app id;
# its service PATH may not include ~/.local/bin. Use the absolute installed
# path so the entry always finds the binary.
exec_path="$prefix/bin/marco"
case "$exec_path" in
    *[!A-Za-z0-9_./-]*)
        escaped=$(printf '%s' "$exec_path" | sed 's/[\\"`$]/\\&/g')
        exec_field="\"$escaped\""
        ;;
    *) exec_field=$exec_path ;;
esac
exec_field=$(printf '%s' "$exec_field" | sed 's/%/%%/g')
if [ -f "$desktop_name" ]; then
    EXEC_LINE=$exec_field awk '
        BEGIN { done = 0 }
        /^Exec=/ { print "Exec=" ENVIRON["EXEC_LINE"]; done = 1; next }
        { print }
        END { if (!done) print "Exec=" ENVIRON["EXEC_LINE"] }
    ' "$desktop_name" > "$desktop_name.tmp"
    mv "$desktop_name.tmp" "$desktop_name"
fi
refresh_caches
if [ "${1:-}" != "--register" ] && command -v xdg-mime >/dev/null 2>&1; then
    PATH="$PATH:/usr/lib/qt6/bin" xdg-mime default $app_id.desktop \
        image/png image/jpeg image/webp image/apng image/gif image/bmp \
        image/tiff image/vnd.microsoft.icon image/x-portable-anymap \
        image/x-portable-bitmap image/x-portable-graymap image/x-portable-pixmap \
        2>/dev/null || true
fi
printf 'Installed Marco under %s\n' "$prefix"
"$prefix/bin/marco" --version || true
case :$PATH: in
    *:$prefix/bin:*) ;;
    *) printf 'Add %s/bin to PATH to run marco by name.\n' "$prefix" ;;
esac
INSTALL
chmod 755 "$ROOT/install.sh"

{
    printf 'Marco %s (%s)\n' "$VERSION" "$MACHINE"
    printf '\n'
    printf 'Portable tarball for Linux.\n'
    printf '\n'
    printf 'Install for the current user (no root):\n'
    printf '  ./install.sh              (also sets Marco as default viewer)\n'
    printf '  ./install.sh --register   (keeps explicit viewer choices)\n'
    printf '  ./install.sh uninstall    (removes binary, launcher and icons)\n'
    printf '\n'
    printf 'Or manually:\n'
    printf '  install -Dm755 marco ~/.local/bin/marco\n'
    printf '  cp -R usr/. ~/.local/\n'
    printf '\n'
    printf 'Runtime: Wayland or X11 session, a Vulkan driver, libxkbcommon and\n'
    printf 'libwayland-client, plus the desktop file-chooser portal. The OCR\n'
    printf 'engine and its Spanish/English data are embedded in the binary; no\n'
    printf 'system tesseract is needed. Your pictures stay where they are.\n'
    printf '\n'
    printf 'Source: %s\n' "$(project_url)"
    printf 'License: MIT (see usr/share/doc/marco/LICENSE).\n'
} > "$ROOT/README.txt"

ARCHIVE=$OUTPUT_DIR/$NAME.tar.gz
rm -f "$ARCHIVE" "$ARCHIVE.sha256"
make_tar "$STAGE" "$ARCHIVE" "$NAME"
( cd "$OUTPUT_DIR" && sha256sum "$(basename "$ARCHIVE")" > "$(basename "$ARCHIVE").sha256" )

note ""
note "Tarball: $ARCHIVE"
note "  bytes:  $(wc -c < "$ARCHIVE" | tr -d ' ')"
note "  sha256: $(cut -d' ' -f1 "$ARCHIVE.sha256")"
exit 0