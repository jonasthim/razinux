"""Fixed installer success/cancellation in a disposable container only.
No host directories, udev sockets, devices or credentials may be mounted here.
The authenticator is a test stand-in, never a product installation component.
"""
import ctypes
import os
from pathlib import Path
import pwd
import shutil
import socket
import struct
import subprocess
import sys
import tempfile
import threading
import time

assert os.geteuid() == 0
assert Path('/.dockerenv').exists() or Path('/run/.containerenv').exists()
assert not Path('/run/udev/control').exists()
image = Path(sys.argv[1]).resolve()
fixture = Path(sys.argv[2]).resolve()
reference = Path(sys.argv[3]).read_bytes()
portable = sys.argv[4:] == ['--portable']
assert len(sys.argv) == 4 or portable
policy = Path('/etc/udev/rules.d/70-razinux.rules')
assert not policy.exists()
qa = pwd.getpwnam('qa')

with tempfile.TemporaryDirectory(prefix='razinux-admin-accept-') as name:
    root = Path(name)
    root.chmod(0o755)
    cache = root / 'user-cache'
    cache.mkdir(mode=0o700)
    os.chown(cache, qa.pw_uid, qa.pw_gid)
    environment = dict(os.environ, TMPDIR=str(cache), DBUS_SESSION_BUS_ADDRESS='unix:path=/no-test-session-bus')

    def request():
        invocation = (['sh', str(image / 'packaging/install.sh'), '--prefix', str(cache / 'installed')]
                      if portable else [str(image), '--appimage-extract-and-run', '--install-access'])
        return subprocess.run(['/usr/sbin/runuser', '-u', 'qa', '--', *invocation],
                              env=environment, capture_output=True, text=True, timeout=30)

    # Cancellation must not install a rule or claim success.
    authenticator = Path('/usr/bin/pkexec')
    authenticator.write_text('#!/bin/sh\nexit 126\n')
    authenticator.chmod(0o755)
    cancelled = request()
    assert cancelled.returncode != 0 and not policy.exists(), cancelled.stderr
    assert 'did not complete' in cancelled.stderr
    if portable:
        assert not (cache / 'installed').exists(), 'cancelled setup changed the user installation'

    # The controlled successful path elevates only the exact fixed operation.
    shutil.copyfile(fixture, authenticator)
    os.chown(authenticator, 0, 0)
    authenticator.chmod(0o4755)
    libc = ctypes.CDLL(None, use_errno=True)
    watch = libc.inotify_init1(os.O_CLOEXEC | os.O_NONBLOCK)
    assert watch >= 0 and libc.inotify_add_watch(watch, b'/tmp', 0x100) >= 0
    observed = []
    stop = threading.Event()

    def observe():
        while not stop.is_set():
            try:
                data = os.read(watch, 65536)
            except BlockingIOError:
                time.sleep(.001)
                continue
            offset = 0
            while offset + 16 <= len(data):
                _, _, _, length = struct.unpack_from('iIII', data, offset)
                offset += 16
                leaf = data[offset:offset+length].split(b'\0')[0].decode()
                offset += length
                if leaf.startswith('razinux-setup.'):
                    path = Path('/tmp') / leaf
                    try:
                        stat = path.stat()
                        observed.append((path, stat.st_uid, stat.st_mode & 0o777))
                    except FileNotFoundError:
                        pass

    thread = threading.Thread(target=observe)
    thread.start()
    try:
        installed = request()
        assert installed.returncode == 0, installed.stderr
        assert 'activation deferred' in installed.stderr
        assert policy.read_bytes() == reference
        assert policy.stat().st_uid == 0 and policy.stat().st_mode & 0o777 == 0o644
        repeated = request()
        assert repeated.returncode == 0 and policy.read_bytes() == reference, repeated.stderr
        if portable:
            for binary in ('razinux', 'razinux-gui', 'razinux-setup'):
                installed_binary = cache / 'installed/bin' / binary
                assert installed_binary.read_bytes() == (image / 'bin' / binary).read_bytes()
                assert installed_binary.stat().st_uid == qa.pw_uid
            assert (cache / 'installed/share/licenses/razinux/LICENSE').is_file()
            assert str(cache / 'installed/bin/razinux-gui') in (cache / 'installed/share/applications/org.razinux.Razinux.desktop').read_text()
            assert (cache / 'installed/share/metainfo/org.razinux.Razinux.appdata.xml').is_file()
    finally:
        stop.set()
        thread.join(timeout=3)
        os.close(watch)
    assert observed, 'installer did not establish its administrator-private helper staging'
    assert all(uid == 0 and mode == 0o700 for _, uid, mode in observed), observed
    assert all(not path.exists() for path, _, _ in observed), 'administrator helper staging was not cleaned'
    assert not any(p.stat().st_uid == 0 for p in cache.rglob('*')), 'administrator wrote inside the user extraction cache'

    # Existing policy must still retry activation and report a refresh failure.
    control = Path('/run/udev/control')
    control.parent.mkdir(parents=True, exist_ok=True)
    with socket.socket(socket.AF_UNIX) as fake_udev:
        fake_udev.bind(str(control))
        udevadm = Path('/usr/bin/udevadm')
        udevadm.write_text('#!/bin/sh\nexit 17\n')
        udevadm.chmod(0o755)
        failed_refresh = request()
        assert failed_refresh.returncode != 0, failed_refresh.stdout
        assert 'udev refresh failed' in failed_refresh.stderr, failed_refresh.stderr
        assert policy.read_bytes() == reference
    control.unlink()
print(f'Container-only {"portable" if portable else "AppImage"} installer cancellation, root-private helper staging, deferred activation, retry and cleanup passed')
