#!/bin/bash
# No host policy, session, input or device access; all installation is disposable.
set -euo pipefail
assets=$(realpath "${1:?release artifact directory required}")
fixtures=$(realpath "${2:?compiled container-only authentication fixture directory required}")
reference=$(realpath packaging/70-razinux.rules)
scripts=$(realpath scripts)
engine=${CONTAINER_ENGINE:-docker}
"$engine" pull ubuntu:24.04
image=$("$engine" image inspect ubuntu:24.04 --format '{{index .RepoDigests 0}}')
[[ "$image" == ubuntu@sha256:* ]]
printf 'AppImage acceptance image: %s\n' "$image"
"$engine" run --rm --tmpfs /sys:ro,nosuid,nodev,noexec,size=1m \
    --mount "type=bind,src=$assets,dst=/packages,readonly" \
    --mount "type=bind,src=$fixtures,dst=/fixtures,readonly" \
    --mount "type=bind,src=$reference,dst=/reference-rule,readonly" \
    --mount "type=bind,src=$scripts,dst=/validation,readonly" "$image" bash -euo pipefail -c '
    printf "#!/bin/sh\nexit 101\n" > /usr/sbin/policy-rc.d
    chmod 755 /usr/sbin/policy-rc.d
    for attempt in 1 2 3; do
        rm -rf /var/lib/apt/lists/*
        if apt-get -o Acquire::http::No-Cache=true update --error-on=any \
            && apt-get -o Acquire::http::No-Cache=true install -y --no-install-recommends \
                libx11-6 libx11-xcb1 libxcursor1 libxi6 libxrender1 libxrandr2 \
                libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 libwayland-egl1 \
                libegl1 libgl1 libgl1-mesa-dri xvfb xauth python3 udev pkexec util-linux; then
            break
        fi
        if [ "$attempt" -eq 3 ]; then exit 1; fi
        sleep "$((attempt * 5))"
    done
    mapfile -t images < <(find /packages -maxdepth 1 -name "*.AppImage" -type f)
    test "${#images[@]}" = 1
    useradd -m qa
    mapfile -t archives < <(find /packages -maxdepth 1 -name "razinux-*-x86_64-unknown-linux-gnu.tar.gz" -type f)
    test "${#archives[@]}" = 1
    mkdir /tmp/portable
    tar -xzf "${archives[0]}" -C /tmp/portable
    mapfile -t portable < <(find /tmp/portable -mindepth 1 -maxdepth 1 -type d)
    test "${#portable[@]}" = 1
    python3 /validation/validate-appimage-admin.py "${portable[0]}" /fixtures/appimage-authenticator /reference-rule --portable
    rm /etc/udev/rules.d/70-razinux.rules
    python3 /validation/validate-appimage-admin.py "${images[0]}" /fixtures/appimage-authenticator /reference-rule
    # Keep the display generation across GUI exits and resident reuse.
    /usr/sbin/runuser -u qa -- xvfb-run -a -s "-screen 0 1600x1000x24 -noreset" env RAZINUX_ACCEPTANCE_XVFB=1 python3 /validation/validate-appimage-resident.py "${images[0]}"
'
