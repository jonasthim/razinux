#!/bin/bash
# Publish only accepted exact-source prerelease assets; never replace a release.
set -euo pipefail
assets=$(realpath "${1:?accepted artifact directory required}")
tag=${2:?matching version tag required}
notes=$(realpath "${3:?authored release notes required}")
[[ "$tag" =~ ^v0\.[0-9]+\.[0-9]+-[0-9A-Za-z][0-9A-Za-z.-]*$ ]] || {
    echo 'Only development prereleases are enabled until verified parity acceptance.' >&2
    exit 1
}
test -s "$notes"
test -f "$assets/release.json"
(cd "$assets" && sha256sum -c SHA256SUMS)
shopt -s nullglob
files=("$assets"/*)
((${#files[@]} > 0))
for file in "${files[@]}"; do test -f "$file" && test ! -L "$file"; done
if gh release view "$tag" --json id >/dev/null 2>&1; then
    echo 'This version already has a release or draft; inspect it rather than replacing assets.' >&2
    exit 1
fi
gh release create "$tag" --verify-tag --draft --prerelease \
    --title "Razinux $tag — development preview" --notes-file "$notes"
# An upload failure intentionally leaves a draft for inspection. No --clobber.
gh release upload "$tag" "${files[@]}"
gh release edit "$tag" --draft=false --prerelease --latest=false
