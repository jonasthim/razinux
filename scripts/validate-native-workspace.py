"""Ordinary-user native package workspace checkpoint on a private Xvfb only."""
import importlib.util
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
assert mode in ('before', 'after', 'unsupported')
spec = importlib.util.spec_from_file_location('workspace_state', Path(__file__).with_name('workspace-upgrade-state.py'))
policy = importlib.util.module_from_spec(spec)
spec.loader.exec_module(policy)
database = Path(os.environ['XDG_STATE_HOME']) / 'razinux/workspace.sqlite3'
expected = json.loads(receipt.read_text()) if mode != 'before' else None

if mode == 'unsupported':
    assert len(sys.argv) == 4 and sys.argv[3].isdigit()
    old_schema = int(sys.argv[3])
    result = subprocess.run(['/usr/bin/razinux', 'service', 'run', '--devices', 'off'],
                            capture_output=True, text=True, timeout=8)
    current = policy.snapshot(database)
    status = subprocess.run(['/usr/bin/razinux', 'service', 'status'], capture_output=True, text=True, timeout=5)
    with receipt.with_suffix('.unsupported-result.json').open('x') as output:
        json.dump({'declared_old_schema': old_schema, 'before': expected, 'after': current,
                   'service_returncode': result.returncode, 'service_stdout': result.stdout,
                   'service_stderr': result.stderr, 'status_returncode': status.returncode,
                   'status_stdout': status.stdout, 'status_stderr': status.stderr}, output, indent=2)
    policy.verify_unsupported(expected, current, result.returncode, result.stderr, old_schema,
                              stdout=result.stdout,
                              status={'returncode': status.returncode, 'stdout': status.stdout, 'stderr': status.stderr})
    print('Native upgrade preserved the unsupported schema without migration:', old_schema)
    sys.exit(0)

assert len(sys.argv) == 3
owned = subprocess.Popen(['/usr/bin/razinux-gui', '--demo'], start_new_session=True)
try:
    deadline = time.monotonic() + 15
    while True:
        assert owned.poll() is None, 'GUI exited before its workspace was ready'
        try:
            current = policy.snapshot(database)
            status = subprocess.run(['/usr/bin/razinux', 'service', 'status'], capture_output=True, text=True, timeout=5)
            if status.returncode == 0:
                assert 'Workspace: connected' in status.stdout and 'Device control: not connected' in status.stdout
                if expected is not None:
                    policy.verify_supported(expected, current)
                break
        except (sqlite3.Error, LookupError):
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

current = policy.snapshot(database)
if expected is None:
    receipt.write_text(json.dumps(current) + '\n')
else:
    policy.verify_supported(expected, current)
print('Native package workspace checkpoint accepted:', mode)
