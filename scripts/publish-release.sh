#!/bin/bash
# Publish accepted exact-source assets without replacing an existing release.
set -euo pipefail
assets=$(realpath "${1:?accepted artifact directory required}")
tag=${2:?matching version tag required}
notes=$(realpath "${3:?authored release notes required}")
accepted=${4:?accepted checksum-manifest digest required}
[[ "$accepted" =~ ^[0-9a-f]{64}$ ]] || {
    echo 'Accepted checksum-manifest digest is malformed.' >&2
    exit 1
}
scripts=$(dirname -- "$0")
title="Razinux $tag"
create_channel=()
publish_channel=()
revision_arg=()
prerelease=false
if [[ "$tag" =~ ^v0\.[0-9]+\.[0-9]+-[0-9A-Za-z][0-9A-Za-z.-]*$ ]]; then
    title+=" — development preview"
    create_channel=(--prerelease)
    publish_channel=(--prerelease --latest=false)
    prerelease=true
elif [[ "$tag" =~ ^v(0|[1-9][0-9]*)\.[0-9]+\.[0-9]+$ ]]; then
    if [[ "$tag" == v0.* ]]; then
        publish_channel=(--latest)
    fi
    revision=$(git rev-parse --verify "refs/tags/$tag^{commit}")
    tag_digest=$(python3 -I "$scripts/accepted-release-digest.py" "$tag" "$revision")
    [[ "$tag_digest" == "$accepted" ]] || {
        echo 'Release tag binds a different candidate.' >&2
        exit 1
    }
    revision_arg=("$revision")
    cmp -s -- "$notes" "$assets/RELEASE_NOTES.md" || {
        echo 'Release notes differ from the accepted assets.' >&2
        exit 1
    }
else
    echo 'A supported release tag is required.' >&2
    exit 1
fi
test -s "$notes"
validated=$(python3 -I "$scripts/validate-release-assets.py" "$assets" "$tag" "${revision_arg[@]}")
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
attempt=$(python3 -I -c 'import uuid; print(uuid.uuid4())')
draft_title="$title ($attempt)"
if ! gh release create "$tag" --verify-tag --draft "${create_channel[@]}" \
        --title "$draft_title" --notes-file "$notes"; then
    # GitHub can commit the draft before reporting an HTTP error to the client.
    # Recover only the empty draft created by this invocation.
    gh release view "$tag" --json name,tagName,isDraft,isPrerelease,assets |
        jq -e --arg title "$draft_title" --arg tag "$tag" --argjson prerelease "$prerelease" \
            '.name == $title and .tagName == $tag and .isDraft == true and .isPrerelease == $prerelease and .assets == []' >/dev/null
fi
# An upload failure intentionally leaves a draft for inspection. No --clobber.
gh release upload "$tag" "${files[@]}"
gh release edit "$tag" --title "$title" --draft=false "${publish_channel[@]}"
