#!/usr/bin/env python3
import json
import os
import socket
import sys
import tempfile
import threading
import time
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from hpl_control import HplControl, HplControlError  # noqa: E402


def serve(path, replies, delay=0.0):
    def run():
        time.sleep(delay)
        server = socket.socket(socket.AF_UNIX)
        server.bind(path)
        server.listen(1)
        conn, _ = server.accept()
        received = b""
        while received.count(b"\n") < len(replies):
            received += conn.recv(4096)
        conn.sendall(b"".join(r.encode() + b"\n" for r in replies)[:-3])
        time.sleep(0.05)
        conn.sendall(b"".join(r.encode() + b"\n" for r in replies)[-3:])
        thread.received = [json.loads(line) for line in received.splitlines()]
        conn.close()
        server.close()
    thread = threading.Thread(target=run)
    thread.start()
    return thread


class HplControlTest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.path = os.path.join(self.dir.name, "s.sock")
        self.hpl = HplControl(self.path)

    def tearDown(self):
        self.hpl.close()
        self.dir.cleanup()

    def test_connect_retries_until_socket_exists(self):
        thread = serve(self.path, ['{"ok":true}'], delay=0.3)
        hpl = self.hpl.connect(attempts=50, delay=0.05)
        self.assertEqual(hpl.send({"cmd": "ping"}), {"ok": True})
        thread.join()

    def test_connect_gives_up(self):
        with self.assertRaises(OSError):
            self.hpl.connect(attempts=2, delay=0.01)

    def test_exchange_pipelines_and_keeps_error_lines_raw(self):
        replies = ['{"ok":true,"a":1}', '{"ok":false,"error":"nope"}']
        thread = serve(self.path, replies)
        hpl = self.hpl.connect(attempts=50, delay=0.05)
        self.assertEqual(hpl.exchange([{"cmd": "x"}, {"cmd": "y"}]), replies)
        thread.join()
        self.assertEqual(thread.received, [{"cmd": "x"}, {"cmd": "y"}])

    def test_send_raises_on_error_reply(self):
        thread = serve(self.path, ['{"ok":false,"error":"bad"}'])
        hpl = self.hpl.connect(attempts=50, delay=0.05)
        with self.assertRaisesRegex(HplControlError, "bad"):
            hpl.send({"cmd": "x"})
        thread.join()


if __name__ == "__main__":
    unittest.main()
