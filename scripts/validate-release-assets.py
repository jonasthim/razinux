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
stable = re.fullmatch(r'[1-9][0-9]*\.[0-9]+\.[0-9]+', version) is not None
if '-' not in version:
    assert len(sys.argv) == 4, 'Regular releases require an exact source revision.'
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
if len(sys.argv) == 4:
    revision = sys.argv[3]
    assert re.fullmatch(r'[0-9a-f]{40}', revision) and manifest['revision'] == revision
    if stable:
        assert manifest['full_synapse_compatibility'] is True and manifest['hardware_settings_writes'] is True, (
            'Stable releases require full parity and hardware writes.'
        )
    else:
        assert version.startswith('0.')
        assert manifest['full_synapse_compatibility'] is False
        assert manifest['gui_backend'] == 'native-interface-inventory'
        assert manifest['demo_backend_available'] is True
        supports_writes = manifest['hardware_settings_writes']
        assert isinstance(supports_writes, bool)
        if supports_writes:
            wired_naga = {
                'usb_vendor_id': '1532',
                'usb_product_id': '008f',
                'firmware': '2.1.0.0',
                'mode': [0, 0],
                'onboard_slot': 1,
            }
            button_scope = {
                **wired_naga,
                'sideplate_buttons': 6,
                'operation': 'Base-layer side-button plain-key remapping',
            }
            dpi_scope = {
                **wired_naga,
                'stage_count': 5,
                'dpi_range': {'min': 100, 'max': 20000, 'step': 50},
                'operation': 'Coupled DPI editing for the active stage',
            }
            scopes = [button_scope, dpi_scope]
            if tuple(map(int, version.split('-', 1)[0].split('.'))) >= (0, 1, 4):
                scopes.append({
                    **wired_naga,
                    'sideplate_buttons': 6,
                    'zone': 'Scroll wheel',
                    'supported_effects': ['Off', 'Static #2468AC'],
                    'brightness_raw': {'scroll_wheel': 191, 'logo': 191, 'backlight': 0},
                    'other_effects': {'logo': 'Off', 'backlight': 'Spectrum'},
                    'operation': 'Scroll-wheel Off and Static lighting',
                })
            assert manifest.get('hardware_write_scope') == scopes, (
                'The release must declare the supported hardware write scope.'
            )
        else:
            assert not manifest.get('hardware_write_scope')
    image = manifest['appimage']
    companion = f'razinux-appimage-runtime-source-relink-{version}.tar.gz'
    assert image['source_relink_artifact'] == companion
    with (root / companion).open('rb') as stream:
        assert hashlib.file_digest(stream, 'sha256').hexdigest() == image['source_relink_sha256']
    assert image['offline_build'] is True
    assert image['changed_fuse_relink_proof']['runtime_source_unchanged'] is True
    assert image['changed_fuse_relink_proof']['all_link_inputs_private'] is True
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
