#!/bin/bash
# Explicit version-to-version acceptance only; never install a package on the host.
set -euo pipefail
old=$(realpath "${1:?old accepted release artifact directory required}")
new=$(realpath "${2:?new accepted release artifact directory required}")
scripts=$(realpath scripts)
unsupported_schema=${3:-}
expected_schema=${4:?expected new workspace schema required}
[[ -z "$unsupported_schema" || "$unsupported_schema" =~ ^[1-9][0-9]{0,3}$ ]] || { printf 'Invalid unsupported schema\n' >&2; exit 2; }
[[ "$expected_schema" =~ ^[1-9][0-9]{0,3}$ ]] || { printf 'Invalid expected schema\n' >&2; exit 2; }
engine=${CONTAINER_ENGINE:-docker}
"$engine" pull fedora:latest
image=$("$engine" image inspect fedora:latest --format '{{index .RepoDigests 0}}')
[[ "$image" == fedora@sha256:* ]]
printf 'RPM upgrade acceptance image: %s\n' "$image"
"$engine" run --rm --env "RAZINUX_UNSUPPORTED_OLD_SCHEMA=$unsupported_schema" --env "RAZINUX_EXPECTED_NEW_SCHEMA=$expected_schema" --tmpfs /sys:ro,nosuid,nodev,noexec,size=1m \
    --mount "type=bind,src=$old,dst=/old,readonly" \
    --mount "type=bind,src=$new,dst=/new,readonly" \
    --mount "type=bind,src=$scripts,dst=/validation,readonly" "$image" bash -euo pipefail -c '
    test ! -S /run/udev/control
    mapfile -t old < <(find /old -maxdepth 1 -name "*.rpm" -type f)
    mapfile -t new < <(find /new -maxdepth 1 -name "*.rpm" -type f)
    test "${#old[@]}" = 1 && test "${#new[@]}" = 1
    old_nevr=$(rpm -qp --qf "%{VERSION}-%{RELEASE}" "${old[0]}")
    new_nevr=$(rpm -qp --qf "%{VERSION}-%{RELEASE}" "${new[0]}")
    test "$old_nevr" != "$new_nevr"
    dnf -y install "${old[0]}" util-linux python3 xorg-x11-server-Xvfb xorg-x11-xauth mesa-dri-drivers
    useradd -m qa
    install -d -m 700 -o qa -g qa /tmp/razinux-upgrade
    for directory in runtime state data config cache; do
        install -d -m 700 -o qa -g qa "/tmp/razinux-upgrade/$directory"
    done
    export XDG_RUNTIME_DIR=/tmp/razinux-upgrade/runtime XDG_STATE_HOME=/tmp/razinux-upgrade/state
    export XDG_DATA_HOME=/tmp/razinux-upgrade/data XDG_CONFIG_HOME=/tmp/razinux-upgrade/config XDG_CACHE_HOME=/tmp/razinux-upgrade/cache
    export DBUS_SESSION_BUS_ADDRESS=unix:path=/no-test-session-bus RAZINUX_ACCEPTANCE_XVFB=1
    /usr/sbin/runuser -u qa -- xvfb-run -a python3 /validation/validate-native-workspace.py before /tmp/razinux-upgrade/saved.json
    printf "preserve private workspace\n" > /tmp/razinux-upgrade/data/keep
    dnf -y upgrade "${new[0]}"
    test "$(rpm -q --qf "%{VERSION}-%{RELEASE}" razinux)" = "$new_nevr"
    rpm -V razinux
    test -f /usr/lib/udev/rules.d/70-razinux.rules
    test -f /usr/share/licenses/razinux/third-party/index.json
    for binary in razinux razinux-gui razinux-setup; do
        /usr/sbin/runuser -u qa -- "/usr/bin/$binary" --version
    done
    install -d -m 700 -o qa -g qa /tmp/razinux-upgrade/fresh-state
    bash /validation/validate-upgraded-workspace.sh /validation/validate-native-workspace.py /tmp/razinux-upgrade/saved.json "$RAZINUX_UNSUPPORTED_OLD_SCHEMA" /tmp/razinux-upgrade/fresh-state /tmp/razinux-upgrade/fresh.json "$RAZINUX_EXPECTED_NEW_SCHEMA"
    grep -Fx "preserve private workspace" /tmp/razinux-upgrade/data/keep
    dnf -y remove razinux
    test ! -e /usr/bin/razinux && test ! -e /usr/bin/razinux-gui && test ! -e /usr/bin/razinux-setup
    test ! -e /usr/lib/udev/rules.d/70-razinux.rules
    test ! -e /usr/share/licenses/razinux && test ! -e /usr/share/doc/razinux
    if test -n "$RAZINUX_UNSUPPORTED_OLD_SCHEMA"; then
        /usr/sbin/runuser -u qa -- python3 -I -B /validation/workspace-checkpoint.py preserved /tmp/razinux-upgrade/state/razinux/workspace.sqlite3 /tmp/razinux-upgrade/saved.json
        /usr/sbin/runuser -u qa -- python3 -I -B /validation/workspace-checkpoint.py preserved /tmp/razinux-upgrade/fresh-state/razinux/workspace.sqlite3 /tmp/razinux-upgrade/fresh.json.post-reopen.json
    else
        /usr/sbin/runuser -u qa -- python3 -I -B /validation/workspace-checkpoint.py preserved /tmp/razinux-upgrade/state/razinux/workspace.sqlite3 /tmp/razinux-upgrade/saved.json.post-reopen.json
    fi
    grep -Fx "preserve private workspace" /tmp/razinux-upgrade/data/keep
    printf "RPM %s -> %s upgrade/remove accepted with preserved workspace; no pre1.0 compatibility guarantee.\n" "$old_nevr" "$new_nevr"
'
