#!/bin/sh
# Portable release installer. Only razinux-setup's fixed access operation is elevated.
set -eu
source_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
binaries="$source_root/bin"
prefix="${HOME:?HOME must name your user directory}/.local"
destdir=
staging=false
usage() { echo 'Usage: sh packaging/install.sh [--binaries DIRECTORY] [--prefix ABSOLUTE_PREFIX | --destdir ABSOLUTE_STAGING_ROOT]'; }
fail() { echo "Razinux installer: $*" >&2; exit 1; }
while [ "$#" -gt 0 ]; do
    case "$1" in
        --binaries|--prefix|--destdir)
            [ "$#" -ge 2 ] || { usage >&2; exit 2; }
            case "$1" in
                --binaries) binaries=$2 ;;
                --prefix) prefix=$2 ;;
                --destdir) destdir=$2; staging=true ;;
            esac
            shift 2 ;;
        --help) usage; exit 0 ;;
        *) usage >&2; exit 2 ;;
    esac
done
[ "$(id -u)" != 0 ] || fail 'Run this installer as your ordinary desktop user. Use a native package manager for system installation.'
case "$prefix" in /*) ;; *) fail 'The prefix must be absolute.' ;; esac
for binary in razinux razinux-gui razinux-setup; do
    [ -f "$binaries/$binary" ] || fail "Missing $binaries/$binary; build or unpack the complete release first."
done
[ -x "$binaries/razinux-setup" ] || fail 'The Rust setup helper is not executable.'
audio_library="$binaries/librazinux_audio.so"
[ -f "$audio_library" ] || audio_library="$binaries/../lib/razinux/librazinux_audio.so"
[ -f "$audio_library" ] || fail 'Missing librazinux_audio.so. Build or unpack the complete release first.'
if [ "$staging" = true ]; then
    [ -n "$destdir" ] || fail 'The staging root must not be empty.'
    case "$destdir" in /*) ;; *) fail 'The staging root must be absolute.' ;; esac
    [ "$destdir" != / ] && [ -d "$destdir" ] && [ ! -L "$destdir" ] || fail 'Use an existing empty private staging directory other than /.'
    [ -z "$(ls -A -- "$destdir")" ] || fail 'Staging requires an empty private directory; existing payloads are preserved.' 
    # Validate the root and install policy before copying any application files.
    "$binaries/razinux-setup" stage-access --root "$destdir"
    prefix="$destdir/usr"
else
    desktop_entry=$("$binaries/razinux-setup" desktop-entry --prefix "$prefix")
    # The helper pins its own running inode and streams it into administrator-
    # private staging. It never authenticates a mutable user-prefix pathname.
    # Always refresh, including recovery from a previous incomplete udev refresh.
    echo 'Administrator authentication refreshes device access. The application stays unprivileged.'
    "$binaries/razinux-setup" request-access || fail 'Device-access installation did not complete. Rerun the installer to retry.'
fi
desktop_name=org.razinux.Razinux
launcher="$prefix/share/applications/$desktop_name.desktop"
install -d "$prefix/bin" "$prefix/lib/razinux" "$prefix/share/applications" "$prefix/share/metainfo" "$prefix/share/icons/hicolor/scalable/apps" "$prefix/share/licenses/razinux"
for binary in razinux razinux-gui razinux-setup; do
    install -m 0755 "$binaries/$binary" "$prefix/bin/$binary"
done
install -m 0644 "$audio_library" "$prefix/lib/razinux/librazinux_audio.so"
if [ "$staging" = true ]; then
    install -m 0644 "$source_root/packaging/razinux.desktop" "$launcher"
else
    printf '%s\n' "$desktop_entry" > "$launcher"
    chmod 0644 "$launcher"
fi
install -m 0644 "$source_root/packaging/$desktop_name.appdata.xml" "$prefix/share/metainfo/"
install -m 0644 "$source_root/docs/design/assets/logo.svg" "$prefix/share/icons/hicolor/scalable/apps/razinux.svg"
install -m 0644 "$source_root/LICENSE" "$prefix/share/licenses/razinux/LICENSE"
for notice in inter-OFL.txt spacegrotesk-OFL.txt jetbrainsmono-OFL.txt; do
    install -m 0644 "$source_root/crates/razinux-gui/assets/fonts/$notice" "$prefix/share/licenses/razinux/$notice"
done
if [ -d "$source_root/share/licenses/razinux/third-party" ]; then
    install -d "$prefix/share/licenses/razinux/third-party"
    cp -R "$source_root/share/licenses/razinux/third-party/." "$prefix/share/licenses/razinux/third-party/"
fi
printf 'Razinux installed in %s\n' "$prefix"
