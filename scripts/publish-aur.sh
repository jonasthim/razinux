#!/bin/bash
# Optional explicit publication of an already accepted stable GitHub release.
set -euo pipefail
task_aur_key=${AUR_SSH_PRIVATE_KEY:-}
export -n task_aur_key
unset AUR_SSH_PRIVATE_KEY
assets=$(realpath "${1:?accepted release artifact directory required}")
receipt=$(realpath "${2:?credential-free validation receipt required}")
: "${GH_REPO:?Set GH_REPO to the accepted GitHub repository}"
version=$(python3 - "$assets/release.json" <<'PY'
import json,re,sys
m=json.load(open(sys.argv[1]))
assert re.fullmatch(r'[1-9][0-9]*\.[0-9]+\.[0-9]+',m['version']), 'AUR automation requires an accepted stable release.'
assert m['full_synapse_compatibility'] is True and m['hardware_settings_writes'] is True, 'Full parity acceptance is required.'
assert m['target']=='x86_64-unknown-linux-gnu'
assert re.fullmatch(r'[0-9a-f]{40}',m['revision'])
print(m['version'])
PY
)
tag="v$version"
(cd "$assets" && sha256sum -c SHA256SUMS)
release=$(gh release view "$tag" --repo "$GH_REPO" --json isDraft,isPrerelease,tagName)
printf '%s' "$release" | python3 -c 'import json,sys; m=json.load(sys.stdin); assert not m["isDraft"] and not m["isPrerelease"] and m["tagName"]==sys.argv[1], "Publish the accepted stable GitHub release first."' "$tag"
revision=$(gh api "repos/$GH_REPO/commits/$tag" --jq .sha)
python3 - "$assets/release.json" "$revision" <<'PY'
import json,sys
assert json.load(open(sys.argv[1]))['revision']==sys.argv[2], 'Release tag and accepted source differ.'
PY
: "${AUR_USERNAME:?Set repository variable AUR_USERNAME}"
: "${task_aur_key:?Set dedicated secret AUR_SSH_PRIVATE_KEY}"
: "${AUR_KNOWN_HOSTS:?Set verified AUR_KNOWN_HOSTS entries from official fingerprints}"
umask 077
temp_base=$(realpath -e -- "${TMPDIR:-/tmp}")
work=$(mktemp -d -- "$temp_base/razinux-aur.XXXXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
recipe="$work/recipe"
mkdir "$recipe"
archive="$assets/razinux-bin-$version-aur.tar.gz"
python3 - "$archive" <<'PY'
import sys,tarfile
with tarfile.open(sys.argv[1],'r:gz') as archive:
    entries=archive.getmembers()
    assert sorted(e.name for e in entries)==['.SRCINFO','PKGBUILD','razinux.install']
    assert all(e.isfile() for e in entries), 'Only regular recipe files are allowed.'
PY
tar -xzf "$archive" -C "$recipe" --no-same-owner
# Data-only verification in the credential job. Never source PKGBUILD or run makepkg here.
python3 -I - "$archive" "$receipt" "$version" <<'PYRECEIPT'
import hashlib,json,sys
with open(sys.argv[1], 'rb') as source:
    digest=hashlib.file_digest(source,'sha256').hexdigest()
with open(sys.argv[2]) as source:
    receipt=json.load(source)
assert receipt=={'schema':1,'version':sys.argv[3],'archive_sha256':digest}, 'Validation receipt does not bind this accepted archive.'
PYRECEIPT
printf '%s\n' "$task_aur_key" > "$work/key"
printf '%s\n' "$AUR_KNOWN_HOSTS" > "$work/known_hosts"
unset task_aur_key GH_TOKEN GITHUB_TOKEN
# Keep paths out of Git's shell command. OpenSSH expands the known-hosts
# path after parsing the option, preserving it as one filename.
export RAZINUX_AUR_KEY_PATH="$work/key"
export RAZINUX_AUR_HOSTS_PATH="$work/known_hosts"
export GIT_SSH_COMMAND='ssh -i "$RAZINUX_AUR_KEY_PATH" -o IdentitiesOnly=yes -o StrictHostKeyChecking=yes -o UserKnownHostsFile=\${RAZINUX_AUR_HOSTS_PATH}'
git -c core.hooksPath=/dev/null clone ssh://aur@aur.archlinux.org/razinux-bin.git "$work/repo"
git -C "$work/repo" config core.hooksPath /dev/null
git -C "$work/repo" config commit.gpgsign false
git -C "$work/repo" config user.name "$AUR_USERNAME"
git -C "$work/repo" config user.email "$AUR_USERNAME@users.noreply.github.com"
cp "$recipe/PKGBUILD" "$recipe/.SRCINFO" "$recipe/razinux.install" "$work/repo/"
git -C "$work/repo" add PKGBUILD .SRCINFO razinux.install
if ! git -C "$work/repo" diff --cached --quiet; then
    git -C "$work/repo" commit -m "Release Razinux $version"
    git -C "$work/repo" push origin HEAD:master
fi
