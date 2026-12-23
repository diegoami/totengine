#!/usr/bin/env python3
"""Scenario source recovery through the real clients (#371).

CIVTOT_HOME=/path/to/CIVTOT python3 tools/check_scenario_recovery.py [--report FILE]

The install is copied to a private temporary folder; only that copy is edited.
1. Chromium (totplay) starts Original/Ph_Auto2.SAV and saves a checkpoint.
2. The source save is overwritten; a new totplay restores the checkpoint.
3. The source save is removed; totdesktop (SDL on a private Xvfb) restores it.
Each restored checkpoint is saved again and must equal the first byte for byte.
As a control, without the private copy the restore must fail.
Scenario entry draws a random seed, so the checkpoint hash differs from run to
run; the claim is the equality within one run.

Needs a built totplay and totdesktop (`cargo build -p totui --features desktop`),
Node with Playwright and Chromium, Xvfb, libX11 and libXtst. The report holds
lengths and SHA-256 values only.
"""
import argparse
import ctypes as c
import hashlib
import json
import os
import secrets
import select
import shutil
import socket
import struct
import subprocess
import tempfile
import time
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = "Original/Ph_Auto2.SAV"


def digest(path):
    data = path.read_bytes()
    return {"length": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def browser(env, saves, *steps):
    """Run one Chromium session against a fresh totplay."""
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        port = probe.getsockname()[1]
    origin = f"http://127.0.0.1:{port}"
    server = subprocess.Popen(
        [str(ROOT / "target/debug/totplay"), "--no-open", f"--port={port}"],
        env=dict(env, TOTENGINE_SAVES=str(saves)), stdout=subprocess.DEVNULL)
    try:
        for _ in range(100):
            try:
                urllib.request.urlopen(origin + "/state", timeout=1).read()
                break
            except OSError:
                time.sleep(.1)
        return subprocess.run(
            ["node", str(ROOT / "tools/check_scenario_recovery.cjs"), origin, *steps],
            env=env, capture_output=True, text=True, timeout=120)
    finally:
        server.terminate()
        server.wait(timeout=10)


class Desktop:
    """totdesktop on a private Xvfb, driven by XTest keys and pointer."""

    def __init__(self, env, saves, folder):
        cookie = secrets.token_bytes(16)

        def field(data):
            return struct.pack(">H", len(data)) + data

        auth = folder / "Xauthority"
        auth.write_bytes(struct.pack(">H", 65535) + field(b"") + field(b"")
                         + field(b"MIT-MAGIC-COOKIE-1") + field(cookie))
        self.server = subprocess.Popen(
            ["Xvfb", "-displayfd", "1", "-screen", "0", "1400x1000x24", "-nolisten", "unix",
             "-nolisten", "inet6", "-listen", "inet", "-auth", str(auth)],
            stdout=subprocess.PIPE, stderr=(folder / "xvfb.log").open("w"), text=True)
        self.app = None
        try:
            self.start(env, saves, folder, auth)
        except BaseException:
            self.close()
            raise

    def start(self, env, saves, folder, auth):
        assert select.select([self.server.stdout], [], [], 10)[0], "Xvfb startup timeout"
        address = "127.0.0.1:" + self.server.stdout.readline().strip()
        os.environ["XAUTHORITY"] = str(auth)
        self.x, self.xt = c.CDLL("libX11.so.6"), c.CDLL("libXtst.so.6")
        ptr, ul = c.c_void_p, c.c_ulong
        self.x.XOpenDisplay.restype = ptr
        self.x.XDefaultRootWindow.restype = ul
        self.x.XDefaultRootWindow.argtypes = [ptr]
        self.x.XStringToKeysym.restype = ul
        self.x.XKeysymToKeycode.restype = c.c_ubyte
        self.x.XKeysymToKeycode.argtypes = [ptr, ul]
        self.x.XSync.argtypes = [ptr, c.c_int]
        self.x.XSetInputFocus.argtypes = [ptr, ul, c.c_int, ul]
        self.x.XQueryTree.argtypes = [ptr, ul, c.POINTER(ul), c.POINTER(ul),
                                      c.POINTER(c.POINTER(ul)), c.POINTER(c.c_uint)]
        self.x.XFetchName.argtypes = [ptr, ul, c.POINTER(c.c_char_p)]
        self.xt.XTestFakeKeyEvent.argtypes = [ptr, c.c_uint, c.c_int, ul]
        self.display = self.x.XOpenDisplay(address.encode())
        assert self.display, "cannot open " + address + ": " + (folder / "xvfb.log").read_text()[-1500:]
        self.trace = folder / "trace.painted.json"
        self.app = subprocess.Popen(
            [str(ROOT / "target/debug/totdesktop")],
            env=dict(env, DISPLAY=address, XAUTHORITY=str(auth), SDL_VIDEODRIVER="x11",
                     TOTENGINE_SAVES=str(saves),
                     TOTENGINE_CLIENT_TRACE=str(folder / "trace.jsonl")))
        window = self.window()
        time.sleep(.5)
        self.target = window
        self.x.XSetInputFocus(self.display, window, 2, 0)
        self.x.XSync(self.display, 0)
        time.sleep(.3)

    def window(self):
        root = self.x.XDefaultRootWindow(self.display)
        for _ in range(100):
            owner, parent = c.c_ulong(), c.c_ulong()
            children, count = c.POINTER(c.c_ulong)(), c.c_uint()
            self.x.XQueryTree(self.display, root, c.byref(owner), c.byref(parent),
                              c.byref(children), c.byref(count))
            for i in range(count.value):
                name = c.c_char_p()
                self.x.XFetchName(self.display, children[i], c.byref(name))
                if name.value and b"ToT Engine" in name.value:
                    return children[i]
            assert self.app.poll() is None, "totdesktop exited before opening a window"
            time.sleep(.05)
        raise RuntimeError("the SDL window did not open")

    def scene(self):
        try:
            return json.loads(self.trace.read_text())
        except (OSError, ValueError):
            return None

    def wait(self, predicate):
        for _ in range(500):
            value = self.scene()
            if value and predicate(value):
                return value
            assert self.app.poll() is None, "totdesktop exited during the route"
            time.sleep(.03)
        raise RuntimeError("UI wait timed out: " + str((self.scene() or {}).get("status")))

    def key(self, name):
        def code(symbol):
            return self.x.XKeysymToKeycode(self.display, self.x.XStringToKeysym(symbol.encode()))

        before = self.scene()
        old = before["revision"] if before else -1
        parts = ["Control_L", name[5:]] if name.startswith("Ctrl+") else [name]
        for part in parts:
            self.xt.XTestFakeKeyEvent(self.display, code(part), 1, 0)
        for part in reversed(parts):
            self.xt.XTestFakeKeyEvent(self.display, code(part), 0, 0)
        self.x.XSync(self.display, 0)
        self.wait(lambda s: s["revision"] > old)

    def click(self, label):
        """Click the painted button `label`; SDL scales and centres the stage."""
        ptr, ul = c.c_void_p, c.c_ulong
        self.x.XGetGeometry.argtypes = [ptr, ul, c.POINTER(ul)] + [c.POINTER(c.c_int)] * 2 \
            + [c.POINTER(c.c_uint)] * 4
        self.x.XTranslateCoordinates.argtypes = [ptr, ul, ul, c.c_int, c.c_int,
                                                 c.POINTER(c.c_int), c.POINTER(c.c_int),
                                                 c.POINTER(ul)]
        self.xt.XTestFakeMotionEvent.argtypes = [ptr, c.c_int, c.c_int, c.c_int, ul]
        self.xt.XTestFakeButtonEvent.argtypes = [ptr, c.c_uint, c.c_int, ul]
        root = self.x.XDefaultRootWindow(self.display)
        other, left, top = ul(), c.c_int(), c.c_int()
        width, height, border, depth = c.c_uint(), c.c_uint(), c.c_uint(), c.c_uint()
        self.x.XGetGeometry(self.display, self.target, c.byref(other), c.byref(left),
                            c.byref(top), c.byref(width), c.byref(height), c.byref(border),
                            c.byref(depth))
        self.x.XTranslateCoordinates(self.display, self.target, root, 0, 0, c.byref(left),
                                     c.byref(top), c.byref(other))
        scene = self.wait(lambda s: any(d.get("text") == label for d in s["draws"]))
        text = next(d for d in scene["draws"] if d.get("text") == label)
        logical = min(1792, max(1024, int(width.value * 768 / height.value)))
        scale = min(width.value / logical, height.value / 768)
        x = left.value + int((width.value - logical * scale) / 2 + (text["x"] + 12) * scale)
        y = top.value + int((height.value - 768 * scale) / 2 + (text["y"] + 8) * scale)
        self.xt.XTestFakeMotionEvent(self.display, -1, x, y, 0)
        self.xt.XTestFakeButtonEvent(self.display, 1, 1, 0)
        self.xt.XTestFakeButtonEvent(self.display, 1, 0, 0)
        self.x.XSync(self.display, 0)
        self.wait(lambda s: s["revision"] > scene["revision"])

    def type(self, slot):
        """Fill the open dialog's empty entry and accept it."""
        for char in slot:
            self.key(char)
        self.wait(lambda s: s.get("entry") and s["entry"]["value"] == slot)
        self.key("Return")

    def close(self):
        for process in (self.app, self.server):
            if process and process.poll() is None:
                process.terminate()
                process.wait(timeout=10)


def run():
    home = Path(os.environ["CIVTOT_HOME"]).resolve()
    with tempfile.TemporaryDirectory(prefix="totengine-recovery-") as scratch:
        scratch = Path(scratch)
        install, saves = scratch / "install", scratch / "saves"
        shutil.copytree(home, install, symlinks=True)
        source = install / SOURCE
        report = {"source": {"path": SOURCE, **digest(source)}}
        env = dict(os.environ, CIVTOT_HOME=str(install))

        def checkpoint(slot):
            return saves / f"{slot}.cth"

        def chromium(*steps):
            done = browser(env, saves, *steps)
            assert done.returncode == 0, done.stderr

        chromium("save", "recover")
        first = checkpoint("recover").read_bytes()
        report["checkpoint"] = digest(checkpoint("recover"))
        copies = list((saves / ".scenario-inputs").iterdir())
        assert len(copies) == 1, copies
        # The private copy is the source's SHA-256 followed by its bytes.
        data = copies[0].read_bytes()
        assert data[:32].hex() == report["source"]["sha256"]
        assert hashlib.sha256(data[32:]).hexdigest() == report["source"]["sha256"]

        source.write_bytes(b"replacement autosave")
        chromium("load", "recover", "chromium")
        assert checkpoint("chromium").read_bytes() == first, "Chromium restore differs"
        report["chromium_after_replacement"] = digest(checkpoint("chromium"))

        source.unlink()
        desktop = Desktop(env, saves, scratch)
        try:
            desktop.wait(lambda s: s["phase"] == "Setup")
            desktop.click("Load engine checkpoint")
            desktop.type("recover")
            desktop.wait(lambda s: s["phase"] == "Human")
            desktop.key("Ctrl+s")
            desktop.type("sdl")
        finally:
            desktop.close()
        assert checkpoint("sdl").read_bytes() == first, "SDL restore differs"
        report["sdl_after_removal"] = digest(checkpoint("sdl"))

        copies[0].rename(scratch / "withheld")
        control = browser(env, saves, "load", "recover", "unexpected")
        assert control.returncode != 0 and not checkpoint("unexpected").exists(), \
            "restore succeeded without source or private copy"
        report["control_without_private_copy"] = "restore refused"
        return report


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="numeric JSON run record")
    args = parser.parse_args()
    text = json.dumps(run(), indent=2) + "\n"
    if args.report:
        args.report.write_text(text)
    print(text, end="")


if __name__ == "__main__":
    main()
