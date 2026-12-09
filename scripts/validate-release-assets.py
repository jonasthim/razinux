#!/usr/bin/env python3
"""Validate the complete x86_64 release set, printing only accepted paths."""
import hashlib
import json
from pathlib import Path
import re
import sys

root = Path(sys.argv[1]).resolve()
version = sys.argv[2].removeprefix('v')
assert re.fullmatch(r'[0-9]+\.[0-9]+\.[0-9]+(?:-[0-9A-Za-z][0-9A-Za-z.-]*)?', version)
names = {
    f'razinux-{version}-x86_64-unknown-linux-gnu.tar.gz',
    f'razinux_{version}_amd64.deb',
    f'razinux-{version.replace("-", "")}-1-x86_64.pkg.tar.zst',
    f'razinux-{version}-1.x86_64.rpm',
    f'Razinux-{version}-x86_64.AppImage',
    f'razinux-bin-{version}-aur.tar.gz',
    f'razinux-appimage-runtime-source-relink-{version}.tar.gz',
    'RELEASE_NOTES.md', 'release.json',
}
assert {p.name for p in root.iterdir()} == names | {'SHA256SUMS'}, 'Incomplete or unexpected release asset set.'
assert all((root / n).is_file() and not (root / n).is_symlink() for n in names | {'SHA256SUMS'})
manifest = json.loads((root / 'release.json').read_text())
assert manifest['version'] == version and manifest['target'] == 'x86_64-unknown-linux-gnu'
checksums = {}
for line in (root / 'SHA256SUMS').read_text().splitlines():
    match = re.fullmatch(r'([0-9a-f]{64})  ([^/\\\x00-\x1f]+)', line)
    assert match, 'Invalid checksum entry.'
    digest, name = match.groups()
    assert name in names and name not in checksums, 'Unexpected or duplicate checksum entry.'
    assert hashlib.file_digest((root / name).open('rb'), 'sha256').hexdigest() == digest, 'Asset digest differs.'
    checksums[name] = digest
assert checksums.keys() == names, 'Every release asset must have one checksum.'
for name in sorted(names | {'SHA256SUMS'}):
    print(root / name)
