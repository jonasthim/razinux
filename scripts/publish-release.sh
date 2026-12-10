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
title="Razinux $tag — development preview"
attempt=$(python3 -I -c 'import uuid; print(uuid.uuid4())')
draft_title="$title ($attempt)"
if ! gh release create "$tag" --verify-tag --draft --prerelease \
        --title "$draft_title" --notes-file "$notes"; then
    # GitHub can commit the draft before reporting an HTTP error to the client.
    # Recover only the empty draft created by this invocation.
    gh release view "$tag" --json name,tagName,isDraft,isPrerelease,assets |
        jq -e --arg title "$draft_title" --arg tag "$tag" \
            '.name == $title and .tagName == $tag and .isDraft == true and .isPrerelease == true and .assets == []' >/dev/null
fi
# An upload failure intentionally leaves a draft for inspection. No --clobber.
gh release upload "$tag" "${files[@]}"
gh release edit "$tag" --title "$title" --draft=false --prerelease --latest=false
