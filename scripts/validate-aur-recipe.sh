#!/bin/bash
# Execute recipe tooling only in a credential-free job, before the SSH job exists.
set -euo pipefail
[[ -z "${AUR_SSH_PRIVATE_KEY:-}" && -z "${AUR_KNOWN_HOSTS:-}" && -z "${SSH_AUTH_SOCK:-}" ]] || {
    echo 'Recipe validation must run without AUR credentials or an SSH agent.' >&2
    exit 1
}
assets=$(realpath "${1:?accepted assets required}")
receipt=$(realpath -m "${2:?output receipt required}")
version=$(python3 -I - "$assets/release.json" <<'PY'
import json,re,sys
m=json.load(open(sys.argv[1]))
assert re.fullmatch(r'[1-9][0-9]*\.[0-9]+\.[0-9]+',m['version'])
assert m['full_synapse_compatibility'] is True and m['hardware_settings_writes'] is True
print(m['version'])
PY
)
archive="$assets/razinux-bin-$version-aur.tar.gz"
# Pin the input before executable metadata validation; never hash modified recipe files.
digest=$(sha256sum "$archive" | cut -d ' ' -f 1)
temp_base=$(realpath -e -- "${TMPDIR:-/tmp}")
work=$(mktemp -d -- "$temp_base/razinux-aur-validation.XXXXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
python3 -I - "$archive" "$work" <<'PY'
import pathlib,sys,tarfile
with tarfile.open(sys.argv[1], 'r:gz') as archive:
    entries=archive.getmembers()
    assert sorted(e.name for e in entries)==['.SRCINFO','PKGBUILD','razinux.install']
    assert all(e.isfile() for e in entries)
    for entry in entries:
        pathlib.Path(sys.argv[2],entry.name).write_bytes(archive.extractfile(entry).read())
PY
(cd "$work" && env -u GH_TOKEN -u GITHUB_TOKEN makepkg --printsrcinfo) > "$work/current.SRCINFO"
python3 -I - "$work/.SRCINFO" "$work/current.SRCINFO" <<'PY'
import pathlib,sys
def fields(path):return sorted(line.strip() for line in pathlib.Path(path).read_text().splitlines() if line.strip() and not line.lstrip().startswith('#'))
assert fields(sys.argv[1])==fields(sys.argv[2]), '.SRCINFO differs from makepkg metadata.'
PY
python3 -I - "$receipt" "$version" "$digest" <<'PY'
import json,pathlib,sys
pathlib.Path(sys.argv[1]).write_text(json.dumps({'schema':1,'version':sys.argv[2],'archive_sha256':sys.argv[3]})+'\n')
PY
