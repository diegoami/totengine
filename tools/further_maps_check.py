#!/usr/bin/env python3
"""The further maps of a new game: the unpatched civ2.bak's 0x405cf6(0), which the new game calls once (0x4175d1) when the first map is
made. It copies that map for each row of @SECONDARY_MAPS and makes of the copy what the row says: undersea 0x407443, underground
0x407a4f, floating 0x405e74, mostly land 0x408a0d, a gas giant 0x406746. Then it numbers the landmasses of every map (0x494515) and
gives every tile its fertility (0x40328f).

Run unchanged: all of that, with rand(). Replaced: the memory of Windows (its handles are addresses here), the pictures of the maps
(0x43abc1, 0x40d166, 0x58a338), the message loop (0x40325c), and the coarse regions of the Go To (0x523e40), which draw nothing and write no
tile. Kind 6, an ordinary map, is not run: ToTEngine makes those maps itself, as the first one.

A case is a seed: `a_case` draws a first map, the settings and the rows, and engine::further_maps draws the same. The vectors hold
the state of the lot and, for each map, a digest of its terrains, landmasses and fertilities, with the ways between the maps.

  CIVTOT_HOME=... python3 tools/further_maps_check.py --out docs/evidence      (or --check docs/evidence)
"""
import argparse
import hashlib
import json
import multiprocessing
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from site_helpers_check import Lcg  # noqa: E402

STOP, STACK, HEAP = 0xFF0, 0x1F0000, 0x1000000
W, H, AREA, CUR, LAST, SEED, TILES = 0x6705A0, 0x6705A2, 0x6705A4, 0x6762F8, 0x6705AE, 0x6705A8, 0x5DEAA8
RAND, KIND, OPTIONS, ROWS, TABLE = 0x5E2590, 0x607782, 0x607638, 0x606C90, 0x66F8B0
SHAPE = (0x5CEAA8, 0x5CEAB0, 0x5CEAB4, 0x5CEAB8)        # land mass, climate, temperature, age
BOUNDS = (0x5E45B0, 0x5E45AC, 0x5E45B4, 0x5E45A8)
WAYS, WAY_COUNT = 0x6031E8, 0x5F5EE4
MAKE, BEGIN, KEEP, NUMBER = 0x405CF6, 0x56F349, 0x56DDA0, 0x494515
ALLOC, LOCK, CLEAR = 0x49AD00, 0x456B90, 0x5B3FF0
QUIET = (0x43ABC1, 0x40325C, 0x523E40, 0x456BB0, 0x456B70, 0x58A338)
PICTURED = 0x40D166                                     # whether a moving picture is there
CASES, FIRST = 240, 1

#: the rows of the installed games, and the kinds of each (numbers only, as the original reads them)
SHIPPED = ((3, 15, 22, 18, 2, 0, 0, 0, 0, 3, 1, 50, 6, 1, 50, 0, 0, 0),
           (4, 25, 30, 0, 0, 0, 0, 0, 0, 12, 1, 50, 8, 1, 50, 3, 1, 50),
           (5, 15, 17, 25, 3, 0, 0, 0, 17, 8, 3, 50, 0, 0, 0, 0, 0, 0),
           (1, 70, 90, 3, 2, 0, 0, 0, 0, 9, 4, 30, 15, 10, 50, 0, 0, 0),
           (2, 0, 0, 38, 2, 30, 30, 60, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
           (3, 15, 30, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0))


def first_map(g, w, h):
    """Discs of terrain in the sea."""
    stride = w // 2
    tiles = bytearray([10]) * (stride * h)
    for _ in range(6 + g.below(14)):
        cx, cy, r, t = g.below(w), g.below(h), 2 + g.below(9), g.below(10)
        river = 0x80 if g.below(4) == 0 else 0
        for y in range(max(0, cy - r), min(h, cy + r + 1)):
            for c in range(stride):
                if abs(2 * c + (y & 1) - cx) + abs(y - cy) <= r:
                    tiles[y * stride + c] = t | river
    return bytes(tiles)


def a_case(seed):
    g = Lcg(seed)
    w, h = 2 * (24 + g.below(40)), 24 + g.below(50)
    case = {"w": w, "h": h, "flat": g.below(4) == 0, "above": g.below(2), "family": 1 + g.below(2),
            "seed": 1 + g.below(0x7FFF), "state": 1 + g.below(0x7FFFFFF), "shape": [g.below(3) - 1 for _ in range(4)]}
    rows = []
    for _ in range(1 + g.below(3)):
        row = list(SHIPPED[g.below(6)])
        if g.below(2):                                  # other numbers than the installed ones
            for n in range(1, 18):
                row[n] = min(127, row[n] * (1 + g.below(6)) // 4)
        rows.append(row)
    case["rows"] = rows
    closed = []
    for _ in range(4):
        closed.append((1 << g.below(10)) if g.below(3) == 0 else 0)
    case["closed"] = closed
    case["yields"] = [[[g.below(4) for _ in range(3)] for _ in range(22)] for _ in range(4)]
    case["first"] = first_map(g, w, h)
    return case


def fnv(data):
    h = 0xCBF29CE484222325
    for b in data:
        h = (h ^ b) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return h


class Original:
    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE, x86_const as x
        self.x = x
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0, 0x1000)
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(0x100000, 0x100000)
        cpu.mem_map(HEAP, 0x2000000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count, optional = struct.unpack_from("<H", binary, pe + 6)[0], struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            _, address, size, raw = struct.unpack_from("<IIII", binary, pe + 24 + optional + 40 * i + 8)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        self.pristine = bytes(cpu.mem_read(0x5CC000, 0x1B4000))
        for address in QUIET:
            cpu.hook_add(UC_HOOK_CODE, lambda *_: self.back(0), begin=address, end=address)
        cpu.hook_add(UC_HOOK_CODE, lambda *_: self.back(0x1004000), begin=PICTURED, end=PICTURED)
        cpu.hook_add(UC_HOOK_CODE, lambda *_: self.back(self.take(self.arg(0))), begin=ALLOC, end=ALLOC)
        cpu.hook_add(UC_HOOK_CODE, lambda *_: self.back(self.arg(0)), begin=LOCK, end=LOCK)
        cpu.hook_add(UC_HOOK_CODE, lambda *_: self.clear(), begin=CLEAR, end=CLEAR)
        cpu.ctl_flush_tb()

    def arg(self, n):
        sp = self.cpu.reg_read(self.x.UC_X86_REG_ESP)
        return struct.unpack("<I", self.cpu.mem_read(sp + 4 + 4 * n, 4))[0]

    def back(self, value):
        x, cpu = self.x, self.cpu
        sp = cpu.reg_read(x.UC_X86_REG_ESP)
        cpu.reg_write(x.UC_X86_REG_EAX, value)
        cpu.reg_write(x.UC_X86_REG_EIP, struct.unpack("<I", cpu.mem_read(sp, 4))[0])
        cpu.reg_write(x.UC_X86_REG_ESP, sp + 4)

    def take(self, size):
        at = self.heap
        self.heap += size + 15 & ~15
        return at

    def clear(self):
        at, value, size = (self.arg(n) for n in range(3))
        self.cpu.mem_write(at, bytes([value & 255]) * size)
        self.back(at)

    def w(self, at, value, kind="<i"):
        self.cpu.mem_write(at, struct.pack(kind, value))

    def r(self, at, kind="<i"):
        return struct.unpack(kind, self.cpu.mem_read(at, struct.calcsize(kind)))[0]

    def run(self, routine, *args):
        frame = struct.pack("<I", STOP) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(STACK, frame)
        self.cpu.reg_write(self.x.UC_X86_REG_ESP, STACK)
        self.cpu.emu_start(routine, STOP)
        assert self.cpu.reg_read(self.x.UC_X86_REG_EIP) == STOP


def world(o, c):
    """What the new game leaves before the call: the first map, its landmasses, the settings and the rules."""
    o.cpu.mem_write(0x5CC000, o.pristine)
    o.heap = HEAP
    o.w(W, c["w"], "<h")
    o.w(H, c["h"], "<h")
    o.w(OPTIONS, 0x8000 if c["flat"] else 0, "<H")
    o.w(KIND, c["family"], "<B")
    o.w(SEED, c["seed"], "<H")
    for at, value in zip(SHAPE, c["shape"]):
        o.w(at, value)
    low, high = (4, c["h"] - 1) if c["above"] else (0, c["h"] - 5)
    for at, value in zip(BOUNDS, (3, c["w"] - 3, low, high)):
        o.w(at, value)
    for n, row in enumerate(c["rows"]):
        o.cpu.mem_write(ROWS + 18 * n, struct.pack("<18b", *row))
    for m in range(4):
        for t in range(22):
            at = TABLE + 792 * m + 24 * t
            o.cpu.mem_write(at + 10, bytes(c["yields"][m][t]))
            o.cpu.mem_write(at + 14, b"\xff\xff")
            o.w(at + 22, -2 if t < 11 and c["closed"][m] >> t & 1 else -1, "<b")
    for n in range(0x400):
        o.w(WAYS + 14 * n + 11, -1, "<b")
    o.w(WAY_COUNT, 0)
    o.run(BEGIN)
    tiles = bytearray()
    for t in c["first"]:
        tiles += bytes([t, 0, 0, 0, 0, 0xF0])
    o.cpu.mem_write(o.r(TILES, "<I"), bytes(tiles))
    o.run(KEEP, 0)
    o.run(NUMBER)
    o.w(RAND, c["state"], "<I")


def make(o, c):
    world(o, c)
    o.run(MAKE, 0)
    maps = []
    for m in range(o.r(LAST, "<h") + 1):
        raw = bytes(o.cpu.mem_read(o.r(0x6762E8 + 4 * m, "<I"), 6 * len(c["first"])))
        maps.append((raw[0::6], raw[3::6], bytes(b & 15 for b in raw[5::6]), raw[1::6]))
    ways = []
    for n in range(o.r(WAY_COUNT)):
        x, y, one, _, x2, y2, other, kind = struct.unpack("<hhbbhhbb", o.cpu.mem_read(WAYS + 14 * n, 12))
        if kind != -1:
            assert (x, y) == (x2, y2)
            ways.append((x, y, one, other, kind))
    return o.r(RAND, "<I"), maps, ways


def line_of(seed):
    global ORIGINAL
    if "ORIGINAL" not in globals():
        ORIGINAL = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes())
    c = a_case(seed)
    state, maps, ways = make(ORIGINAL, c)
    digests = [f"{fnv(t):016x}:{fnv(lands):016x}:{fnv(fertile):016x}" for t, lands, fertile, _ in maps]
    way = ";".join(",".join(map(str, w)) for w in ways) or "-"
    return f"{seed} {state:08x} {way} {' '.join(digests)}", [r[0] for r in c["rows"]], len(c["first"])


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--out", type=Path)
    p.add_argument("--check", type=Path)
    p.add_argument("--cases", type=int, default=CASES)
    a = p.parse_args()
    if not os.environ.get("CIVTOT_HOME"):
        p.error("set CIVTOT_HOME")
    with multiprocessing.Pool(os.cpu_count()) as pool:
        done = pool.map(line_of, range(FIRST, FIRST + a.cases), chunksize=2)
    vectors = "# seed rand-state ways terrain:landmass:fertility of each map\n" + "\n".join(d[0] for d in done) + "\n"
    kinds = {k: sum(d[1].count(k) for d in done) for k in range(1, 6)}
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(), "routine": "0x405cf6",
              "cases": a.cases, "maps_by_kind": kinds, "tiles_of_the_first_maps": sum(d[2] for d in done),
              "declaration": " ".join(__doc__.split()), "vectors_sha256": hashlib.sha256(vectors.encode()).hexdigest()}
    texts = {"further-maps-vectors.txt": vectors, "further-maps.json": json.dumps(report, indent=2) + "\n"}
    for name, text in texts.items():
        if a.out:
            (a.out / name).write_text(text)
        if a.check and (a.check / name).read_text() != text:
            sys.exit(f"{name} does not regenerate")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
