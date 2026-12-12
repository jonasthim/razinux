#!/usr/bin/env python3
"""Verify the packaged EQ worker with a private PipeWire server and copy filter."""

from contextlib import contextmanager, ExitStack
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time


REMOTE = "razinux-package-eq"
CAPTURE = "razinux.package-test.input"
PLAYBACK = "razinux.package-test.output"
SERVER = """
context.properties = { core.daemon = true core.name = razinux-package-eq }
context.spa-libs = {
    audio.convert.* = audioconvert/libspa-audioconvert
    support.* = support/libspa-support
}
context.modules = [
    { name = libpipewire-module-protocol-native }
    { name = libpipewire-module-metadata }
    { name = libpipewire-module-spa-node-factory }
    { name = libpipewire-module-client-node }
    { name = libpipewire-module-access }
    { name = libpipewire-module-adapter }
]
context.objects = [
    { factory = adapter args = {
        factory.name = support.null-audio-sink
        node.name = razinux-package-target
        media.class = Audio/Sink
        audio.position = [ FL FR ]
        adapter.auto-port-config = { mode = dsp monitor = true position = preserve }
    } }
]
"""
FILTER = """
{
    audio.channels = 2
    audio.position = [ FL FR ]
    filter.graph = {
        nodes = [
            { type = builtin name = left label = copy }
            { type = builtin name = right label = copy }
        ]
        inputs = [ "left:In" "right:In" ]
        outputs = [ "left:Out" "right:Out" ]
    }
    capture.props = {
        node.name = razinux.package-test.input
        media.class = Audio/Sink
        filter.smart = true
    }
    playback.props = { node.name = razinux.package-test.output }
}
"""


def stop(process):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=4)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=4)


def wait_for(check, description):
    limit = time.monotonic() + 8
    while time.monotonic() < limit:
        if result := check():
            return result
        time.sleep(0.06)
    raise RuntimeError(description)


def check_package(binary):
    cli = [str(binary)]
    if binary.suffix == ".AppImage":
        cli += ["--appimage-extract-and-run", "--razinux-cli"]

    with tempfile.TemporaryDirectory(prefix="razinux-eq-") as directory, ExitStack() as stack:
        runtime = Path(directory)
        endpoint = runtime / REMOTE
        listener = stack.enter_context(socket.socket(socket.AF_UNIX, socket.SOCK_STREAM))
        listener.bind(str(endpoint))
        listener.listen()
        inode = endpoint.stat().st_ino
        arguments = runtime / "copy-filter.args"
        arguments.write_text(FILTER)
        (runtime / "server.conf").write_text(SERVER)
        env = os.environ | {
            "XDG_RUNTIME_DIR": directory,
            "XDG_CONFIG_HOME": directory,
            "XDG_STATE_HOME": directory,
            "XDG_CACHE_HOME": directory,
            "PIPEWIRE_RUNTIME_DIR": directory,
            "PIPEWIRE_REMOTE": REMOTE,
        }
        for key in (
            "PIPEWIRE_CONFIG_DIR", "PIPEWIRE_CONFIG_NAME",
            "PIPEWIRE_CONFIG_PREFIX", "PIPEWIRE_NO_CONFIG",
        ):
            env.pop(key, None)

        def graph():
            return json.loads(subprocess.check_output(["pw-dump"], env=env, timeout=4))

        def filter_nodes():
            return {
                item["info"]["props"]["node.name"]: item["id"]
                for item in graph()
                if item["type"] == "PipeWire:Interface:Node"
                and item["info"]["props"].get("node.name") in (CAPTURE, PLAYBACK)
            }

        def inventory():
            result = json.loads(
                subprocess.check_output(cli + ["audio-sinks", "--json"], env=env, timeout=6)
            )
            sink, = result["sinks"]
            assert sink["node_name"] == "razinux-package-target" and sink["stereo"], sink
            return result["graph_cookie"], sink["serial"]

        @contextmanager
        def server():
            # PipeWire's systemd activation contract uses descriptor 3 owned by
            # the child. Keep the listener open across both server processes.
            shell = """exec 3<&"$1"
export LISTEN_PID=$$ LISTEN_FDS=1
exec pipewire -c server.conf
"""
            process = subprocess.Popen(
                ["bash", "-ec", shell, "pipewire-activate", str(listener.fileno())],
                env=env | {"PIPEWIRE_CONFIG_DIR": directory},
                pass_fds=(listener.fileno(),),
                stdout=subprocess.DEVNULL,
            )
            try:
                assert endpoint.stat().st_ino == inode
                graph()
                yield process
            finally:
                stop(process)

        def worker(cookie):
            return cli + ["--internal-eq-route", str(cookie), str(arguments)]

        def active_route(cookie):
            route = subprocess.Popen(
                worker(cookie), env=env, stdout=subprocess.DEVNULL,
                stderr=subprocess.PIPE, text=True,
            )
            stack.callback(stop, route)

            def active_nodes():
                nodes = filter_nodes()
                return nodes if nodes.keys() == {CAPTURE, PLAYBACK} else None

            return route, wait_for(active_nodes, "filter nodes did not appear")

        with server() as original:
            first_cookie, serial = inventory()
            route, nodes = active_route(first_cookie)
            subprocess.run(
                ["pw-cli", "destroy", str(nodes[PLAYBACK])], env=env, check=True, timeout=4
            )
            _, report = route.communicate(timeout=6)
            assert route.returncode == 1 and "PipeWire removed the route" in report, report
            wait_for(lambda: not filter_nodes(), "filter nodes survived worker exit")

            route, _ = active_route(first_cookie)
            stop(original)
            _, report = route.communicate(timeout=6)
            assert route.returncode == 1, (route.returncode, report)
            assert "PipeWire removed the route" in report or "PipeWire core disconnected" in report, report

        with server():
            replacement_cookie, replacement_serial = inventory()
            assert replacement_cookie != first_cookie and replacement_serial == serial
            stale = subprocess.run(worker(first_cookie), env=env, capture_output=True, timeout=6, text=True)
            assert stale.returncode == 1 and "the PipeWire graph changed" in stale.stderr, stale
            assert not filter_nodes()

    print(f"{binary.name}: EQ worker handled filter removal and refused the replacement graph")


if len(sys.argv) != 2 or os.geteuid() == 0:
    sys.exit("Run check-packaged-eq-graph.py RAZINUX_OR_APPIMAGE as an ordinary user")
check_package(Path(sys.argv[1]).resolve(strict=True))
