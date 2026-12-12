#!/bin/bash
# Acceptance runs only in an isolated container; never install on the host.
set -euo pipefail
assets=$(realpath "${1:?release artifact directory required}")
eq_check=$(realpath scripts/check-packaged-eq-graph.py)
engine=${CONTAINER_ENGINE:-docker}
"$engine" pull fedora:latest
image=$("$engine" image inspect fedora:latest --format '{{index .RepoDigests 0}}')
[[ "$image" == fedora@sha256:* ]]
printf 'RPM acceptance image: %s\n' "$image"
"$engine" run --rm --mount "type=bind,src=$assets,dst=/packages,readonly" \
    --mount "type=bind,src=$eq_check,dst=/check-packaged-eq-graph.py,readonly" "$image" bash -euo pipefail -c '
    mapfile -t packages < <(find /packages -maxdepth 1 -name "*.rpm" -type f)
    test "${#packages[@]}" = 1
    package=${packages[0]}
    rpm -qp --info "$package"
    rpm -qp --requires "$package"
    rpm -qp --scripts "$package"
    rpm --checksig --nosignature "$package"
    dnf -y install "$package"
    test -f /usr/lib/udev/rules.d/70-razinux.rules
    test -x /usr/bin/razinux-setup
    test -f /usr/lib/razinux/librazinux_audio.so
    test -f /usr/share/licenses/razinux/third-party/index.json
    test -f /usr/share/licenses/razinux/third-party/rust-standard-library/COPYRIGHT-library.html
    rpm -V razinux
    dnf -y install util-linux pipewire pipewire-utils python3
    useradd -m qa
    for binary in razinux razinux-gui razinux-setup; do
        /usr/sbin/runuser -u qa -- "/usr/bin/$binary" --version
    done
    images=(/packages/*.AppImage)
    test "${#images[@]}" = 1
    test -f "${images[0]}"
    /usr/sbin/runuser -u qa -- python3 -I /check-packaged-eq-graph.py /usr/bin/razinux
    /usr/sbin/runuser -u qa -- python3 -I /check-packaged-eq-graph.py "${images[0]}"
    dnf -y install xorg-x11-server-Xvfb xorg-x11-xauth mesa-dri-drivers
    install -d -m 700 -o qa -g qa /tmp/razinux-runtime /tmp/razinux-config /tmp/razinux-data /tmp/razinux-state /tmp/razinux-cache
    /usr/sbin/runuser -u qa -- env XDG_RUNTIME_DIR=/tmp/razinux-runtime XDG_CONFIG_HOME=/tmp/razinux-config XDG_DATA_HOME=/tmp/razinux-data XDG_STATE_HOME=/tmp/razinux-state XDG_CACHE_HOME=/tmp/razinux-cache xvfb-run -a /usr/bin/razinux-gui --smoke-test
    install -d -m 700 -o qa -g qa /tmp/razinux-data/razinux
    printf "preserve private workspace\n" > /tmp/razinux-data/razinux/keep
    dnf -y remove razinux
    test ! -e /usr/bin/razinux
    test ! -e /usr/bin/razinux-gui
    test ! -e /usr/bin/razinux-setup
    test ! -e /usr/lib/razinux
    test ! -e /usr/lib/udev/rules.d/70-razinux.rules
    test ! -e /usr/share/licenses/razinux
    test ! -e /usr/share/doc/razinux
    grep -Fx "preserve private workspace" /tmp/razinux-data/razinux/keep
    printf "RPM install, ordinary-user smoke and removal passed; live udev/upgrade acceptance remains separate.\n"
'
