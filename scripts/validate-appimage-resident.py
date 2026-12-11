"""Ordinary-user acceptance of our own isolated GUI/helper under Xvfb."""
import ctypes as C
import hashlib
import os
from pathlib import Path
import re
import sqlite3
import subprocess as S
import sys
import tempfile
import time

image = Path(sys.argv[1]).resolve()
assert os.geteuid() != 0
assert os.environ.get('RAZINUX_ACCEPTANCE_XVFB') == '1', 'Run only under the acceptance harness private Xvfb'
root = Path(tempfile.mkdtemp(prefix='razinux-package-resident-'))
runtime = root / 'runtime'
runtime.mkdir(mode=0o700)
env = dict(os.environ, XDG_CACHE_HOME=str(root / 'cache'), XDG_RUNTIME_DIR=str(runtime), XDG_STATE_HOME=str(root / 'state'),
           XDG_CONFIG_HOME=str(root / 'config'), XDG_DATA_HOME=str(root / 'data'))
cli = [str(image), '--appimage-extract-and-run', '--razinux-cli']
client_cache = root / 'client-cache'
client_cache.mkdir(mode=0o700)
env['TMPDIR']=str(client_cache)
env.pop('WAYLAND_DISPLAY',None)
env['DBUS_SESSION_BUS_ADDRESS']='unix:path='+str(root/'no-session-bus')
owned = []

def command(*args):
    return S.run(cli + list(args), env=env, capture_output=True, text=True, timeout=8)

def until(check, timeout=12):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        result = check()
        if result:
            return result
        time.sleep(.05)
    raise AssertionError('Acceptance condition timed out')

def read_saved():
    path = root / 'state/razinux/workspace.sqlite3'
    if not path.exists():
        return None
    try:
        with sqlite3.connect(f'{path.as_uri()}?mode=ro', uri=True) as db:
            row = db.execute('SELECT generation, document FROM workspace_snapshot WHERE singleton=1').fetchone()
        return (row[0], hashlib.sha256(row[1].encode()).hexdigest()) if row else None
    except sqlite3.Error:
        return None

def start_window(phase):
    log_path = root / f'gui-{phase}.log'
    with log_path.open('wb') as log:
        child = S.Popen([str(image), '--appimage-extract-and-run', '--demo'], env=env,
                        stdout=log, stderr=log, start_new_session=True)
    owned.append(child)

    def running_window():
        status = child.poll()
        assert status is None, f'GUI exited with status {status}'
        return window()

    try:
        return child, until(running_window)
    except AssertionError as error:
        with log_path.open('rb') as log:
            log.seek(max(0, log_path.stat().st_size - 8192))
            detail = log.read().decode(errors='replace').strip()
        reason = detail or 'No GUI output was captured.'
        raise AssertionError(f'AppImage GUI during {phase}: {error}\n{reason}') from error

def window():
    x=C.CDLL('libX11.so.6')
    x.XOpenDisplay.argtypes=[C.c_char_p];x.XOpenDisplay.restype=C.c_void_p
    x.XDefaultRootWindow.argtypes=[C.c_void_p];x.XDefaultRootWindow.restype=C.c_ulong
    x.XQueryTree.argtypes=[C.c_void_p,C.c_ulong,C.POINTER(C.c_ulong),C.POINTER(C.c_ulong),C.POINTER(C.POINTER(C.c_ulong)),C.POINTER(C.c_uint)]
    x.XFetchName.argtypes=[C.c_void_p,C.c_ulong,C.POINTER(C.c_char_p)]
    x.XFree.argtypes=[C.c_void_p];x.XCloseDisplay.argtypes=[C.c_void_p]
    display=x.XOpenDisplay(None);assert display
    root_window=C.c_ulong();parent=C.c_ulong();children=C.POINTER(C.c_ulong)();count=C.c_uint()
    try:
        assert x.XQueryTree(display,x.XDefaultRootWindow(display),C.byref(root_window),C.byref(parent),C.byref(children),C.byref(count))
        for i in range(count.value):
            name=C.c_char_p()
            if x.XFetchName(display,children[i],C.byref(name)) and name.value:
                match=name.value.startswith(b'Razinux');x.XFree(C.cast(name,C.c_void_p))
                if match:return children[i]
        return None
    finally:
        if children:x.XFree(children)
        x.XCloseDisplay(display)

# Send WM_DELETE_WINDOW only to our window on this isolated X server.
class Data(C.Union):
    _fields_ = [('l', C.c_long * 5)]
class Message(C.Structure):
    _fields_ = [('type',C.c_int),('serial',C.c_ulong),('send_event',C.c_int),
                ('display',C.c_void_p),('window',C.c_ulong),('message_type',C.c_ulong),
                ('format',C.c_int),('data',Data)]
class Event(C.Union):
    _fields_ = [('client',Message),('pad',C.c_long * 24)]

def close_window(identifier, child):
    x = C.CDLL('libX11.so.6')
    x.XOpenDisplay.argtypes=[C.c_char_p];x.XOpenDisplay.restype=C.c_void_p
    x.XInternAtom.argtypes=[C.c_void_p,C.c_char_p,C.c_int];x.XInternAtom.restype=C.c_ulong
    x.XSendEvent.argtypes=[C.c_void_p,C.c_ulong,C.c_int,C.c_long,C.POINTER(Event)]
    x.XFlush.argtypes=[C.c_void_p];x.XCloseDisplay.argtypes=[C.c_void_p]
    display=x.XOpenDisplay(None);assert display
    e=Event();e.client.type=33;e.client.display=display;e.client.window=identifier
    e.client.message_type=x.XInternAtom(display,b'WM_PROTOCOLS',0);e.client.format=32
    e.client.data.l[0]=x.XInternAtom(display,b'WM_DELETE_WINDOW',0)
    assert x.XSendEvent(display,identifier,0,0,C.byref(e)) != 0
    x.XFlush(display);x.XCloseDisplay(display)
    assert child.wait(timeout=8)==0

def instance():
    result=command('service','status')
    if result.returncode:
        return None
    assert 'Workspace: connected' in result.stdout and 'Device control: not connected' in result.stdout
    return result.stdout.splitlines()[0]

try:
    first,identifier=start_window('first-launch');saved=until(read_saved);identity=until(instance)
    import socket,struct
    with socket.socket(socket.AF_UNIX) as peer:
        peer.connect(str(runtime/'razinux/session.sock'))
        pid,uid,gid=struct.unpack('3i',peer.getsockopt(socket.SOL_SOCKET,socket.SO_PEERCRED,12))
    assert uid==os.getuid()
    executable=Path(os.readlink(f'/proc/{pid}/exe'))
    daemon_cache=next(p for p in executable.parents if p.name.startswith('.appimage-'))
    assert daemon_cache.parent==root/'state/razinux'
    assert not executable.is_relative_to(client_cache)
    close_window(identifier,first)
    assert executable.is_file(), 'GUI cleanup retired resident extraction'
    assert instance()==identity and read_saved()==saved
    second,identifier=start_window('resident-reuse')
    assert until(instance)==identity and until(read_saved)==saved
    close_window(identifier,second)
    assert instance()==identity and read_saved()==saved
    assert command('service','stop').returncode==0
    until(lambda: command('service','status').returncode != 0)
    until(lambda: not daemon_cache.exists())
    third,identifier=start_window('resident-restart')
    assert until(read_saved)==saved
    restarted=until(instance);assert restarted != identity
    close_window(identifier,third)
    assert instance()==restarted and read_saved()==saved
    print('Development AppImage GUI close/reopen, independent daemon extraction, stop cleanup/restart and saved intent accepted:', root)
finally:
    for child in owned:
        if child.poll() is None:
            import signal
            os.killpg(child.pid,signal.SIGTERM)
            try:child.wait(timeout=5)
            except S.TimeoutExpired:os.killpg(child.pid,signal.SIGKILL);child.wait(timeout=5)
    command('service','stop')
    until(lambda: not list((root/'state/razinux').glob('.appimage-*')), timeout=8)
