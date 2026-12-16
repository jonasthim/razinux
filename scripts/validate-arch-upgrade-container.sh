#!/bin/bash
# The caller verifies both complete release bundles against their CI sources.
# Build recipes as an ordinary user and install packages only inside this container.
set -euo pipefail
old=$(realpath "${1:?old accepted release artifact directory required}")
new=$(realpath "${2:?new accepted release artifact directory required}")
scripts=$(realpath scripts)
unsupported_schema=${3:-}
expected_schema=${4:?expected new workspace schema required}
[[ -z "$unsupported_schema" || "$unsupported_schema" =~ ^[1-9][0-9]{0,3}$ ]] || { printf 'Invalid unsupported schema\n' >&2; exit 2; }
[[ "$expected_schema" =~ ^[1-9][0-9]{0,3}$ ]] || { printf 'Invalid expected schema\n' >&2; exit 2; }
engine=${CONTAINER_ENGINE:-docker}
"$engine" pull docker.io/library/archlinux:base
image=$("$engine" image inspect docker.io/library/archlinux:base --format '{{index .RepoDigests 0}}')
[[ "$image" =~ ^(docker\.io/library/)?archlinux@sha256:[a-f0-9]{64}$ ]]
printf 'Arch upgrade acceptance image: %s\n' "$image"
"$engine" run --rm -i --env "RAZINUX_UNSUPPORTED_OLD_SCHEMA=$unsupported_schema" --env "RAZINUX_EXPECTED_NEW_SCHEMA=$expected_schema" --tmpfs /sys:ro,nosuid,nodev,noexec,size=1m \
    --mount "type=bind,src=$old,dst=/old,readonly" \
    --mount "type=bind,src=$new,dst=/new,readonly" \
    --mount "type=bind,src=$scripts,dst=/validation,readonly" "$image" bash -euo pipefail -s <<'CONTAINER'
    test ! -S /run/udev/control
    test -z "$(find /dev -maxdepth 1 -name 'hidraw*')"
    pacman-key --init
    pacman-key --populate archlinux
    pacman -Syu --noconfirm --needed base-devel python xorg-server-xvfb xorg-xauth mesa util-linux
    useradd -m qa
    workspace=/tmp/razinux-upgrade
    install -d -m 700 -o qa -g qa "$workspace"

    build_recipe() {
        local assets=$1 recipe=$2 version
        install -d -m 700 "$recipe"
        version=$(python3 -I - "$assets" "$recipe" <<'PY'
import json, re, sys, tarfile
from pathlib import Path

assets, recipe = map(Path, sys.argv[1:])
version = json.loads((assets / 'release.json').read_text())['version']
assert re.fullmatch(r'[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z][0-9A-Za-z.-]*)?', version)
with tarfile.open(assets / f'razinux-bin-{version}-aur.tar.gz', 'r:gz') as archive:
    entries = archive.getmembers()
    assert sorted(entry.name for entry in entries) == ['.SRCINFO', 'PKGBUILD', 'razinux.install']
    assert all(entry.isfile() for entry in entries)
    for entry in entries:
        (recipe / entry.name).write_bytes(archive.extractfile(entry).read())
print(version)
PY
        )
        cp "$assets/razinux-${version//-/}-1-x86_64.pkg.tar.zst" "$recipe/"
        chown -R qa:qa "$recipe"
        /usr/sbin/runuser -u qa -- bash -euc 'cd "$1" && makepkg --nodeps --noconfirm' bash "$recipe"
    }

    build_recipe /old "$workspace/old"
    build_recipe /new "$workspace/new"
    mapfile -t old < <(find "$workspace/old" -maxdepth 1 -name 'razinux-bin-*.pkg.tar.zst' -type f)
    mapfile -t new < <(find "$workspace/new" -maxdepth 1 -name 'razinux-bin-*.pkg.tar.zst' -type f)
    test "${#old[@]}" = 1 && test "${#new[@]}" = 1
    old_package=$(pacman -Qp "${old[0]}")
    new_package=$(pacman -Qp "${new[0]}")
    [[ "$old_package" == 'razinux-bin '* && "$new_package" == 'razinux-bin '* ]]
    test "$(vercmp "${new_package#razinux-bin }" "${old_package#razinux-bin }")" -gt 0
    pacman -U --noconfirm "${old[0]}"
    test "$(pacman -Q razinux-bin)" = "$old_package"
    for directory in runtime state data config cache; do
        install -d -m 700 -o qa -g qa "$workspace/$directory"
    done
    export XDG_RUNTIME_DIR="$workspace/runtime" XDG_STATE_HOME="$workspace/state"
    export XDG_DATA_HOME="$workspace/data" XDG_CONFIG_HOME="$workspace/config" XDG_CACHE_HOME="$workspace/cache"
    export DBUS_SESSION_BUS_ADDRESS=unix:path=/no-test-session-bus RAZINUX_ACCEPTANCE_XVFB=1
    /usr/sbin/runuser -u qa -- xvfb-run -a python3 /validation/validate-native-workspace.py before "$workspace/saved.json"
    printf 'preserve private workspace\n' > "$workspace/data/keep"
    pacman -U --noconfirm "${new[0]}"
    test "$(pacman -Q razinux-bin)" = "$new_package"
    pacman -Qk razinux-bin
    test -f /usr/lib/udev/rules.d/70-razinux.rules
    test -f /usr/share/licenses/razinux/third-party/index.json
    for binary in razinux razinux-gui razinux-setup; do
        /usr/sbin/runuser -u qa -- "/usr/bin/$binary" --version
    done
    install -d -m 700 -o qa -g qa "$workspace/fresh-state"
    bash /validation/validate-upgraded-workspace.sh /validation/validate-native-workspace.py "$workspace/saved.json" "$RAZINUX_UNSUPPORTED_OLD_SCHEMA" "$workspace/fresh-state" "$workspace/fresh.json" "$RAZINUX_EXPECTED_NEW_SCHEMA"
    grep -Fx 'preserve private workspace' "$workspace/data/keep"
    pacman -R --noconfirm razinux-bin
    for path in /usr/bin/razinux /usr/bin/razinux-gui /usr/bin/razinux-setup /usr/lib/udev/rules.d/70-razinux.rules /usr/share/licenses/razinux /usr/share/doc/razinux; do
        test ! -e "$path"
    done
    if test -n "$RAZINUX_UNSUPPORTED_OLD_SCHEMA"; then
        /usr/sbin/runuser -u qa -- python3 -I -B /validation/workspace-checkpoint.py preserved "$workspace/state/razinux/workspace.sqlite3" "$workspace/saved.json"
        /usr/sbin/runuser -u qa -- python3 -I -B /validation/workspace-checkpoint.py preserved "$workspace/fresh-state/razinux/workspace.sqlite3" "$workspace/fresh.json.post-reopen.json"
    else
        /usr/sbin/runuser -u qa -- python3 -I -B /validation/workspace-checkpoint.py preserved "$workspace/state/razinux/workspace.sqlite3" "$workspace/saved.json.post-reopen.json"
    fi
    grep -Fx 'preserve private workspace' "$workspace/data/keep"
    printf 'Arch %s -> %s upgrade/remove accepted with preserved workspace.\n' "$old_package" "$new_package"
CONTAINER
