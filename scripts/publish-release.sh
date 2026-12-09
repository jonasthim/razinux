#!/bin/bash
# Publish only accepted exact-source prerelease assets; never replace a release.
set -euo pipefail
assets=$(realpath "${1:?accepted artifact directory required}")
tag=${2:?matching version tag required}
notes=$(realpath "${3:?authored release notes required}")
accepted=${4:?accepted checksum-manifest digest required}
[[ "$accepted" =~ ^[0-9a-f]{64}$ ]] || {
    echo 'Accepted checksum-manifest digest is malformed.' >&2
    exit 1
}
[[ "$tag" =~ ^v0\.[0-9]+\.[0-9]+-[0-9A-Za-z][0-9A-Za-z.-]*$ ]] || {
    echo 'Only development prereleases are enabled until verified parity acceptance.' >&2
    exit 1
}
test -s "$notes"
validated=$(python3 -I "$(dirname -- "$0")/validate-release-assets.py" "$assets" "$tag")
actual=$(sha256sum -- "$assets/SHA256SUMS")
actual=${actual%% *}
[[ "$actual" == "$accepted" ]] || {
    echo 'Downloaded assets differ from the accepted checksum manifest; no release was created.' >&2
    exit 1
}
mapfile -t files <<< "$validated"
if gh release view "$tag" --json id >/dev/null 2>&1; then
    echo 'This version already has a release or draft; inspect it rather than replacing assets.' >&2
    exit 1
fi
gh release create "$tag" --verify-tag --draft --prerelease \
    --title "Razinux $tag — development preview" --notes-file "$notes"
# An upload failure intentionally leaves a draft for inspection. No --clobber.
gh release upload "$tag" "${files[@]}"
gh release edit "$tag" --draft=false --prerelease --latest=false
