"""Ordinary-user native package workspace checkpoint on a private Xvfb only."""
import hashlib
import json
import os
from pathlib import Path
import signal
import sqlite3
import subprocess
import sys
import time

assert os.geteuid() != 0 and os.environ.get('RAZINUX_ACCEPTANCE_XVFB') == '1'
assert os.environ.get('DBUS_SESSION_BUS_ADDRESS') == 'unix:path=/no-test-session-bus'
mode, receipt = sys.argv[1], Path(sys.argv[2])
assert mode in ('before', 'after')
expected = json.loads(receipt.read_text()) if mode == 'after' else None
owned = subprocess.Popen(['/usr/bin/razinux-gui', '--demo'], start_new_session=True)
try:
    deadline = time.monotonic() + 15
    while True:
        assert owned.poll() is None, 'GUI exited before its workspace was ready'
        try:
            with sqlite3.connect('file:' + os.environ['XDG_STATE_HOME'] + '/razinux/workspace.sqlite3?mode=ro', uri=True) as db:
                row = db.execute('SELECT generation, document FROM workspace_snapshot WHERE singleton=1').fetchone()
            status = subprocess.run(['/usr/bin/razinux', 'service', 'status'], capture_output=True, text=True, timeout=5)
            if row and status.returncode == 0:
                assert 'Workspace: connected' in status.stdout and 'Device control: not connected' in status.stdout
                current = {'generation': row[0], 'document_sha256': hashlib.sha256(row[1].encode()).hexdigest()}
                if expected is not None:
                    assert current == expected, 'Package upgrade changed saved workspace intent'
                else:
                    receipt.write_text(json.dumps(current) + '\n')
                break
        except sqlite3.Error:
            pass
        assert time.monotonic() < deadline, 'Workspace did not become ready'
        time.sleep(.05)
finally:
    if owned.poll() is None:
        os.killpg(owned.pid, signal.SIGTERM)
        try:
            owned.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(owned.pid, signal.SIGKILL)
            owned.wait(timeout=5)
    stopped = subprocess.run(['/usr/bin/razinux', 'service', 'stop'], capture_output=True, text=True, timeout=8)
    assert stopped.returncode == 0, stopped.stderr
print('Native package workspace checkpoint accepted:', mode)
