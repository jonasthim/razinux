#!/bin/sh
# Elevated fixed installer: receive only the caller's pinned running helper inode.
set -eu
test "$#" = 1
umask 077
setup=$(/usr/bin/mktemp -d /tmp/razinux-setup.XXXXXXXXXX) || exit 1
trap '/bin/rm -rf -- "$setup"' EXIT
trap 'exit 143' HUP INT TERM
TMPDIR=$setup
export TMPDIR
unset APPDIR NO_CLEANUP TARGET_APPIMAGE
ulimit -f 65536
/usr/bin/cat > "$setup/helper"
test -f "$setup/helper" && test ! -L "$setup/helper"
/usr/bin/chmod 500 -- "$setup/helper"
printf '%s  %s\n' "$1" "$setup/helper" | /usr/bin/sha256sum --check --status
/usr/bin/env -i PATH=/usr/bin:/bin LANG=C "$setup/helper" install-access
