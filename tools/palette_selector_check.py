#!/usr/bin/env python3
"""Original palette routines and map selector (#566), executed whole from the unpatched civ2.bak under
Unicorn: the civ colour `0x48c820(civ)`, the sprite recolour `0x58bc6d(old, new)` (thiscall) and the map
selector `0x56e2c3(map, redraw, force)`. The wrapper `0x48c7e0` only forwards its four arguments and `this` to
`0x59bccb` (a drawing call): nothing to port.

* **Colour `0x48c820`**: a civ's colour is the palette dword `[0x606da4 + 16 * idx]` where `idx` is the
  word `[0x606f4e + 60 * leader]` and `leader` the civ's leader word `[0x5f68ae + 3348 * civ]`; civ 0 takes
  palette entry 0 directly.
* **Recolour `0x58bc6d`**: on a sprite object (`+0x14` top, `+0x1c` bottom, `+0x34` size, `+0x38` the
  locked buffer, `+0x3c` the unit size) locks the buffer when it is not (`0x58b969`, which stores the
  result of `0x59a009`; a log `0x58fa3b` first), then for each of bottom - top rows skips a dword, reads the
  length dword, divides it by the unit size into a pixel count and replaces every 16-bit pixel equal to
  `old` by `new`; a buffer it locked is released (`0x58b9a1`: `+0x38` becomes the result of `0x59a039`).
* **Map selector `0x56e2c3`**: a map below 0 is the last map index `[0x6705ae]`, above it map 0; the same
  map as the current `[0x6762f8]` without the force flag does nothing. Otherwise the working globals
  (`0x60765e`, `0x60765f`, words `0x607660`, `0x607662`) are saved into per-map arrays for the current
  map and loaded from the new map's; the per-map pointers and tables (`0x6762e8`, `0x676318`, `0x679048`, the
  `0x670518..0x670530` block, the region maps `0x674ea8`, `0x672850`, `0x678f28`, `0x676300`) are loaded into
  the working copies and 21 blocks are copied (`0x5b1060`) from the new map's record into the working
  areas; the current map becomes the new one; then 22 windows are redrawn (`0x40d166`, `0x40d1d7`, `0x58a338`
  or `0x58af9c`, recorded) and, with the flag, `0x577774` is called.

Run unchanged: the routines and `0x5b1060`, `0x402a30`, `0x58b9d9`. Recorded: the window and drawing calls
named above, the locks and the log. The data region `0x5c0000..0x680000` is filled with a hash of the
seed and the address, so the copies are compared by the hash of the bytes written. The vectors hold
synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import steal_tech_check as sc  # noqa: E402

REGION = (0x5C0000, 0x680000)
BUF = 0x720000  # the recolour object at BUF, its pixels at BUF + 0x1000
RECORDED = {0x40D166: ("w166", 1, 0), 0x40D1D7: ("w1d7", 1, 0), 0x58A338: ("a338", 0, 0),
            0x58AF9C: ("af9c", 2, 8), 0x577774: ("7774", 0, 0), 0x59A009: ("lock", 1, 0),
            0x59A039: ("unlock", 1, 0), 0x58FA3B: ("log", 1, 0)}


class Lcg:
    """The case generator both this probe and the Rust replay use (seed -> the whole case)."""

    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF

    def next(self):
        self.x = (self.x * 1664525 + 1013904223) & 0xFFFFFFFF
        return self.x >> 16

    def below(self, n):
        return self.next() % n


def fill_byte(seed, address):
    """The byte of the seeded image at an address (also the Rust replay's)."""
    v = (address * 2654435761 + seed * 40503 + 12345) & 0xFFFFFFFF
    v ^= v >> 15
    v = (v * 2246822519) & 0xFFFFFFFF
    v ^= v >> 13
    return (v >> 8) & 0xFF


def colour_case(seed):
    g = Lcg(seed)
    civ = g.below(8)
    leader = g.below(24)
    idx = g.below(32)
    colour = (g.below(65536) << 16) | g.below(65536)
    return {"seed": seed, "civ": civ, "leader": leader, "idx": idx, "colour": colour}


def recolour_case(seed):
    g = Lcg(seed)
    top = g.below(5)
    rows = g.below(4)
    unit = 1 + g.below(3)
    locked = g.below(3) != 0
    old = g.below(4)
    new = 10 + g.below(5)
    pixels = []
    for _ in range(rows + 1):  # one more row than counted, beyond the object's height
        m = g.below(6)
        hdr = g.below(65536)
        pixels.append({"hdr": hdr, "m": m, "px": [g.below(4) for _ in range(m)]})
    return {"seed": seed, "top": top, "rows": rows, "unit": unit, "locked": locked, "old": old,
            "new": new, "data": pixels}


def selector_case(seed):
    g = Lcg(seed)
    last = g.below(4)
    cur = g.below(last + 1)
    arg = g.below(last + 4) - 1
    force = g.below(2)
    redraw = g.below(2)
    side = g.below(2)
    asks = [(0, 0x4000, 0x1000000, 0x4000 | 0x1000000)[g.below(4)] | g.below(1024) for _ in range(22)]
    first = [(0, 0x1000000, 0x4000)[g.below(3)] | g.below(1024) for _ in range(22)]
    return {"seed": seed, "last": last, "cur": cur, "arg": arg, "force": force, "redraw": redraw, "side": side,
            "asks": asks, "first": first}


def fnv(writes):
    h = 0xCBF29CE484222325
    for a in sorted(writes):
        for b in struct.pack("<IB", a, writes[a]):
            h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


class Original(sc.Original):
    FIRST_STOP = 3

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
        self.writes = []
        self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=REGION[0], end=REGION[1] - 1)
        self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=BUF, end=BUF + 0x2000 - 1)
        for address in RECORDED:
            self.cpu.hook_add(UC_HOOK_CODE, self._rec(address), begin=address, end=address)

    def _write(self, _cpu, _access, address, size, value, _user):
        self.writes.append((address, size, value & ((1 << (8 * size)) - 1)))

    def _rec(self, address):
        name, nargs, pop = RECORDED[address]

        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<2i", cpu.mem_read(esp + 4, 8))[:nargs]
            result = 0
            text = name + "".join(f":{a}" for a in args)
            if address in (0x58A338, 0x58AF9C, 0x577774):
                text += f":{cpu.reg_read(self.cx_reg):x}"
            if address == 0x40D166:
                c = self.case
                n = self.asked.get(args[0], 0)
                self.asked[args[0]] = n + 1
                result = c["first"][args[0]] if n == 0 else c["asks"][args[0]] | 0x4000
            elif address == 0x59A009:
                result = BUF + 0x1000
            self.calls.append(text)
            cpu.reg_write(self.ax, result)
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])
        return hook

    def finals(self):
        final = {}
        for address, size, value in self.writes:
            for k in range(size):
                final[address + k] = (value >> (8 * k)) & 0xFF
        return final

    def run_colour(self, c):
        self.reset()
        self.case = c
        civ = c["civ"]
        if civ:
            self.w(0x5F68AE + 3348 * civ, c["leader"], "<h")
        leader = c["leader"] if civ else 0
        self.w(0x606F4E + 60 * leader, c["idx"], "<h")
        self.w(0x606DA4 + 16 * c["idx"], c["colour"], "<I")
        self.call(0x48C820, civ)
        return self.cpu.reg_read(self.ax) & 0xFFFFFFFF

    def run_recolour(self, c):
        self.reset()
        self.case = c
        rows = c["rows"]
        data = bytearray()  # includes the trailing row
        for row in c["data"]:
            data += struct.pack("<II", row["hdr"], row["m"] * c["unit"])
            for p in row["px"]:
                data += struct.pack("<H", p)
        self.cpu.mem_write(BUF + 0x1000, bytes(data) + bytes(16))
        self.w(BUF + 0x14, c["top"], "<I")
        self.w(BUF + 0x1C, c["top"] + rows, "<I")
        self.w(BUF + 0x34, len(data), "<I")
        self.w(BUF + 0x38, BUF + 0x1000 if c["locked"] else 0, "<I")
        self.w(BUF + 0x3C, c["unit"], "<I")
        self.writes = []
        self.cpu.reg_write(self.cx_reg, BUF)
        self.call(0x58BC6D, c["old"], c["new"])
        w = self.finals()
        return {a - BUF: v for a, v in w.items()}, list(self.calls)

    def run_selector(self, c):
        self.reset()
        self.case = c
        self.asked = {}
        seed = c["seed"]
        image = bytes(fill_byte(seed, a) for a in range(*REGION))
        self.cpu.mem_write(REGION[0], image)
        self.w(0x6705AE, c["last"], "<h")
        self.w(0x6762F8, c["cur"], "<i")
        self.w(0x5CECF4, c["side"], "<I")
        self.w(0x5CECF0, 0x640000, "<I")
        self.writes = []
        self.call(0x56E2C3, c["arg"], c["redraw"], c["force"])
        w = self.finals()
        scal = {k: self.r(a, f) for k, (a, f) in
                {"cur": (0x6762F8, "<i"), "g5e": (0x60765E, "<B"), "g5f": (0x60765F, "<B"),
                 "w660": (0x607660, "<H"), "w662": (0x607662, "<H")}.items()}
        return len(w), fnv(w), scal, list(self.calls)


def run(binary, kind, count, seed0):
    o = Original(binary)
    lines = []
    for i in range(count):
        seed = seed0 + 17 * i
        if kind == "C":
            c = colour_case(seed)
            lines.append(f"C {seed} -> {o.run_colour(c)}")
        elif kind == "R":
            c = recolour_case(seed)
            w, calls = o.run_recolour(c)
            ws = ",".join(f"{a:x}={v:x}" for a, v in sorted(w.items())) or "-"
            lines.append(f"R {seed} -> {ws} {' '.join(calls) or '-'}")
        else:
            c = selector_case(seed)
            n, h, s, calls = o.run_selector(c)
            sc_ = ",".join(f"{k}={v}" for k, v in s.items())
            lines.append(f"M {seed} -> {n} {h:x} {sc_} {' '.join(calls) or '-'}")
    return lines


HEADER = ("# C seed -> colour | R seed -> writes(offset=byte) calls | M seed -> nwrites fnv scalars calls. The "
          "seed draws the whole case (Lcg of tools/palette_selector_check.py, replayed by engine::palette "
          "and engine::map_select)\n")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=1000)
    p.add_argument("--selector-count", type=int, default=500)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    lines = (run(binary, "C", a.count, 31000) + run(binary, "R", a.count, 41000)
             + run(binary, "M", a.selector_count, 51000))
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x48c820 civ colour, 0x58bc6d recolour, 0x56e2c3 map selector",
              "cases": {"colour": a.count, "recolour": a.count, "selector": a.selector_count},
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
