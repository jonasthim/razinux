#!/bin/sh
# Elevated fixed installer: snapshot and verify selected bytes before execution.
set -eu
test "$#" = 2
umask 077
setup=$(/usr/bin/mktemp -d /tmp/razinux-setup.XXXXXXXXXX) || exit 1
trap '/bin/rm -rf -- "$setup"' EXIT
trap 'exit 143' HUP INT TERM
TMPDIR=$setup
export TMPDIR
unset APPDIR NO_CLEANUP TARGET_APPIMAGE
/usr/bin/cp --no-dereference -- "$1" "$setup/image"
test -f "$setup/image" && test ! -L "$setup/image"
/usr/bin/chmod 500 -- "$setup/image"
printf '%s  %s\n' "$2" "$setup/image" | /usr/bin/sha256sum --check --status
"$setup/image" --appimage-extract-and-run --razinux-setup install-access
