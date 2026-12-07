#!/usr/bin/env python3
"""
Client for the in-engine headless control server (see
HPL2/core/include/system/HeadlessControl.h). Talks newline-delimited JSON
over a Unix domain socket to drive/monitor a running game process, instead
of attaching gdb by hand (see PORTING_NOTES.md for the pain that caused).

The server only exists in a process launched with OPENHPL_HEADLESS_SOCKET
set to a socket path - it's a no-op otherwise, so this never affects normal
play.

As a library:

    from hpl_control import HplControl
    with HplControl("/tmp/openhpl-test.sock") as hpl:
        print(hpl.send({"cmd": "state"}))
        hpl.send({"cmd": "teleport", "x": 1, "y": 2, "z": 3})
        hpl.send({"cmd": "run_script", "line": 'AddTinderboxes(1, "Player")'})
        hpl.send({"cmd": "screenshot", "path": "/tmp/check.bmp"})
        hpl.send({"cmd": "quit"})

As a CLI (one command, flat key=value args become JSON fields; values that
parse as a number/true/false are sent as that type, everything else as a
string):

    scripts/hpl_control.py --socket /tmp/openhpl-test.sock state
    scripts/hpl_control.py --socket /tmp/openhpl-test.sock teleport x=1 y=2 z=3
    scripts/hpl_control.py --socket /tmp/openhpl-test.sock run_script line='AddTinderboxes(1, "Player")'
"""

import argparse
import json
import os
import socket
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ohpl_game import game  # noqa: E402


OURS_SINK = "ohpl-ours"
RUNTIME = Path(os.environ.get("XDG_RUNTIME_DIR", f"/run/user/{os.getuid()}"))
XDG_CACHE = Path(os.environ.get("XDG_CACHE_HOME", Path.home() / ".cache"))
GAME = game()
SCRATCH = Path(GAME.scratch)


def pid_start(p):
    try:
        return Path(f"/proc/{p}/stat").read_text().rpartition(")")[2].split()[19]
    except (OSError, IndexError):
        return None


def write_pidfile(path, p):
    Path(path).write_text(f"{p} {pid_start(p) or ''}")


def pidfile_pid(path):
    try:
        p, _, start = Path(path).read_text().partition(" ")
        p = int(p)
        if start and pid_start(p) != start:
            return None
        os.kill(p, 0)
        return p
    except (OSError, ValueError):
        return None


def muted_env(env=None):
    """Route a headless instance's OpenAL output to the ohpl-ours null sink."""
    sinks = subprocess.run(["pactl", "list", "short", "sinks"], capture_output=True, text=True).stdout
    if f"\t{OURS_SINK}\t" not in sinks:
        subprocess.run(["pactl", "load-module", "module-null-sink", f"sink_name={OURS_SINK}",
                        f"sink_properties=device.description={OURS_SINK}"], capture_output=True)
    # own application.name so stream-restore never ties the user's real runs to the null sink
    return dict(os.environ if env is None else env, ALSOFT_DRIVERS="pulse", ALSOFT_PULSE_DEFAULT=OURS_SINK,
                OPENHPL_SOUND_DEVICE=OURS_SINK, PULSE_SINK=OURS_SINK, PULSE_PROP=f"application.name={OURS_SINK}")


class HplControlError(RuntimeError):
    pass


class HplControl:
    def __init__(self, socket_path, timeout=10.0):
        self.socket_path = socket_path
        self.timeout = timeout
        self._sock = None
        self._buf = b""

    def connect(self, attempts=1, delay=0.5):
        for attempt in range(attempts):
            sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            sock.settimeout(self.timeout)
            try:
                sock.connect(self.socket_path)
                self._sock = sock
                return self
            except OSError:
                sock.close()
                if attempt + 1 == attempts:
                    raise
                time.sleep(delay)

    def close(self):
        if self._sock is not None:
            self._sock.close()
            self._sock = None

    def __enter__(self):
        return self.connect()

    def __exit__(self, exc_type, exc_val, exc_tb):
        self.close()

    def exchange(self, requests):
        if self._sock is None:
            raise HplControlError("not connected - use as a context manager or call connect() first")
        self._sock.sendall(b"".join((json.dumps(r, ensure_ascii=False) + "\n").encode("utf-8") for r in requests))
        lines = []
        while len(lines) < len(requests):
            while b"\n" not in self._buf:
                chunk = self._sock.recv(1 << 20)
                if not chunk:
                    raise HplControlError("connection closed before a response line arrived")
                self._buf += chunk
            line, _, self._buf = self._buf.partition(b"\n")
            lines.append(line.decode("utf-8", "replace"))
        return lines

    def send(self, request):
        response = json.loads(self.exchange([request])[0])
        if not response.get("ok", False):
            raise HplControlError(response.get("error", "unknown error"))
        return response


def _coerce_value(raw):
    if raw == "true":
        return True
    if raw == "false":
        return False
    try:
        if "." in raw or "e" in raw or "E" in raw:
            return float(raw)
        return int(raw)
    except ValueError:
        return raw


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--socket", required=True, help="path to the OPENHPL_HEADLESS_SOCKET socket")
    parser.add_argument("--timeout", type=float, default=10.0)
    parser.add_argument("cmd", help="command name, e.g. state / teleport / run_script / screenshot / quit")
    parser.add_argument("fields", nargs="*", help="key=value pairs added as request fields")
    args = parser.parse_args()

    request = {"cmd": args.cmd}
    for field in args.fields:
        if "=" not in field:
            parser.error(f"expected key=value, got: {field!r}")
        key, _, raw_val = field.partition("=")
        request[key] = _coerce_value(raw_val)

    try:
        with HplControl(args.socket, timeout=args.timeout) as hpl:
            response = hpl.send(request)
    except (OSError, HplControlError) as e:
        print(f"error: {e}", file=sys.stderr)
        sys.exit(1)

    print(json.dumps(response, indent=2))


if __name__ == "__main__":
    main()
