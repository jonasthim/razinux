"""Verify that each extracted package carries the same loadable Rust audio processors."""

import ctypes
import hashlib
import json
from pathlib import Path
import stat
import sys


class DescriptorPrefix(ctypes.Structure):
    _fields_ = [
        ("id", ctypes.c_ulong),
        ("label", ctypes.c_char_p),
        ("properties", ctypes.c_int),
        ("name", ctypes.c_char_p),
        ("maker", ctypes.c_char_p),
        ("copyright", ctypes.c_char_p),
        ("port_count", ctypes.c_ulong),
    ]


def verify(root, metadata):
    paths = [root / metadata[key] for key in ("portable_path", "native_path")]
    libraries = [path for path in paths if path.is_file() and not path.is_symlink()]
    assert len(libraries) == 1, f"{root}: expected one packaged EQ library"
    library = libraries[0]
    assert stat.S_IMODE(library.stat().st_mode) == 0o644, library
    assert hashlib.sha256(library.read_bytes()).hexdigest() == metadata["sha256"], library
    binary = ctypes.CDLL(str(library.resolve()))
    descriptor = binary.ladspa_descriptor
    descriptor.argtypes = [ctypes.c_ulong]
    descriptor.restype = ctypes.POINTER(DescriptorPrefix)
    first = descriptor(0)
    assert first and first.contents.label == b"razinux_blackshark_eq", library
    second = descriptor(1)
    assert first.contents.port_count == 4 and second, library
    assert second.contents.label == b"razinux_leviathan_stereo" and second.contents.port_count == 4, library
    third = descriptor(2)
    assert third and third.contents.label == b"razinux_leviathan_stereo_eq", library
    assert third.contents.port_count == 4 and not descriptor(3), library
    print(f"Verified the stereo audio library in {root}")


if len(sys.argv) < 3:
    sys.exit("Usage: check-packaged-audio.py RELEASE_JSON EXTRACTED_ROOT [ROOT ...]")

audio = json.loads(Path(sys.argv[1]).read_text())["audio_plugin"]
assert audio["portable_path"] == "lib/razinux/librazinux_audio.so"
assert audio["native_path"] == "usr/lib/razinux/librazinux_audio.so"
assert audio["sample_rate_hz"] == 48000
assert audio["vendor_configuration_bundled"] is False
for directory in sys.argv[2:]:
    verify(Path(directory), audio)
