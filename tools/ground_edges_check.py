#!/usr/bin/env python3
"""The soft edges between two kinds of ground, painted by the unpatched civ2.bak under Unicorn, pixel by pixel.

**Loading.** The original cuts the grounds, the mask ("Dither"), the picture of the unexplored ("Blank") and the one that land
shows towards the sea out of an installed `Terrain1` sheet with its own cutter 0x43bb4d, and puts the quarters together
with its own loop 0x43b13a..0x43b33d, fills and blits included.

**Drawing.** The blocks 0x46549f..0x4657a0 (the ground and its neighbours' quarters) and 0x4661b9..0x466433 (the unexplored)
of the tile routine 0x464ebc then paint a tile of a small map onto a surface. Compared are which quarters they paint and
every pixel of the tile in 15-bit colour, as a hash.

A sheet of sixteen terrains is ToTPP's: its cells stand 165 pixels lower and its tables are the patch's own. There the
original's loop and blits paint, with the places read in TOTPP.dll (0x1001cf0a, 0x1001cf8e), and the choice of the quarters is
this probe's own. Those lines say so.

Replaced: the allocator, locks, the log, SetRect, IntersectRect and OffsetRect. The palette's colour 10, which the mask is
painted without, is black as in every palette of the installation. No picture leaves this program, only hashes.

  python3 tools/ground_edges_check.py --write | --check
"""
import argparse
import hashlib
import json
import os
import random
import struct
import sys
from collections import Counter
from pathlib import Path

import sprite_key_check as cutter

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
VECTORS, REPORT = EVIDENCE / "ground-edges-vectors.txt", EVIDENCE / "ground-edges.json"
CUT, BLIT, SCALE = 0x43BB4D, 0x58B589, 0x68E1F8
LOOP, LOOP_END = 0x43B13A, 0x43B33D
GROUND, GROUND_END, DARK, DARK_END = 0x46549F, 0x4657A0, 0x4661B9, 0x466433
SURFACE, QUARTERS, BLANK = 0x5E7898, 0x5E8A58, 0x5EF5B0
VARIANTS = (0x5F1500, 0x5F1A20, 0x5F1D10)
FRAME, HEAD, TABLE, SPARE, TILES = 0x10C000, 0x804000, 0x805000, 0x807000, 0x7F0000
SEA, UNSEEN = 12, 11
UNDER = 0x1234                                        # what the surface holds before a tile is painted
SHEETS = ("Original", "FallRome", "Fantasy", "Midgard", "Scifi", "Scenario/Roman Civil Wars", "Scenario/ToT_AE-1200BC",
          "Scenario/ToT_Constantine", "Scenario/Hannibal", "Scenario/china")
TILES_A_SHEET = 60


def read_sheet(path):
    """A BMP of 16 (15-bit colour as it stands) or 24 bits, as the original's loader keeps it."""
    data = path.read_bytes()
    offset, = struct.unpack_from("<I", data, 10)
    width, height, _, depth = struct.unpack_from("<iiHH", data, 18)
    assert depth in (16, 24) and height > 0
    size = depth // 8
    stride = (size * width + 3) & ~3
    rows = []
    for y in range(height):
        row = data[offset + (height - 1 - y) * stride:][:size * width]
        if depth == 16:
            rows += [v & 0x7FFF for v in struct.unpack(f"<{width}H", row)]
        else:
            rows += [(row[i + 2] >> 3) << 10 | (row[i + 1] >> 3) << 5 | row[i] >> 3 for i in range(0, 3 * width, 3)]
    return width, height, rows


class Original(cutter.Original):
    def __init__(self, binary):
        from unicorn import UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EBP
        super().__init__(binary)
        self.bp, self.painted = UC_X86_REG_EBP, []
        self.stubs[cutter.STUBS + 0x20] = (12, self.offset_rect)
        self.cpu.hook_add(UC_HOOK_CODE, self.stub, begin=cutter.STUBS + 0x20, end=cutter.STUBS + 0x20)
        self.cpu.hook_add(UC_HOOK_CODE, lambda cpu, *_: self.painted.append(cpu.reg_read(self.cx)), begin=BLIT, end=BLIT)
        self.cpu.ctl_flush_tb()

    def offset_rect(self, a):
        sign = lambda v: v - (v >> 31 << 32)
        r = struct.unpack("<4i", self.cpu.mem_read(a[0], 16))
        self.cpu.mem_write(a[0], struct.pack("<4i", r[0] + sign(a[1]), r[1] + sign(a[2]), r[2] + sign(a[1]), r[3] + sign(a[2])))
        return 1

    def surface(self, width, height, pixels):
        cpu = self.cpu
        for address, value in ((cutter.SETRECT_IAT, cutter.STUBS), (cutter.INTERSECT_IAT, cutter.STUBS + 0x10), (0x691A6C, cutter.STUBS + 0x20),
                               (SCALE, TABLE), (HEAD + 0x14, 1)):
            self.u32(address, value)
        cpu.mem_write(TABLE, struct.pack("<2048i", *range(2048)))
        cpu.mem_write(cutter.PIXELS, struct.pack(f"<{len(pixels)}H", *pixels))
        for y in range(height):
            self.u32(cutter.ROWS + 4 * y, 2 * width * y)
        cpu.mem_write(SURFACE, bytes(0x80))
        cpu.mem_write(SURFACE + 0x14, struct.pack("<4I", 0, 0, width, height))
        for at, value in ((8, HEAD), (0xC, 2 * width), (0x10, 2 * width), (0x34, cutter.PIXELS), (0x38, cutter.ROWS), (0x40, HEAD), (0x44, 2)):
            self.u32(SURFACE + at, value)

    def cdecl(self, address, *args, this=0):
        esp = 0x10F000
        self.cpu.mem_write(esp, struct.pack(f"<{len(args) + 1}I", 0x100000, *[a & 0xFFFFFFFF for a in args]))
        self.cpu.reg_write(self.sp, esp)
        self.cpu.reg_write(self.cx, this)
        self.cpu.emu_start(address, 0x100000, count=5_000_000)
        assert self.cpu.reg_read(self.ip) == 0x100000, f"{address:x}"

    def fragment(self, start, stop, count=40_000_000):
        self.cpu.reg_write(self.sp, FRAME - 0x500)
        self.cpu.reg_write(self.bp, FRAME)
        self.cpu.emu_start(start, stop, count=count)
        assert self.cpu.reg_read(self.ip) == stop, hex(self.cpu.reg_read(self.ip))

    def cells(self, grounds):
        """The places of the last row's cells: mask, unexplored, towards the sea."""
        y = 33 * grounds + 84
        return (1, y), (131, y), (196, y)

    def load(self, sheet, grounds):
        """All pictures of a sheet of eleven grounds, as the original keeps them."""
        self.heap = cutter.HEAP
        self.surface(*sheet)
        self.cpu.mem_write(FRAME - 0x300, bytes(0x340))
        self.cpu.mem_write(QUARTERS, bytes(0xDD0))
        for v, base in enumerate(VARIANTS):
            for t in range(grounds):
                self.cdecl(CUT, base + 0x44 * t, 1 + 65 * v, 1 + 33 * t)
        mask, blank, shore = self.cells(grounds)
        self.cdecl(CUT, FRAME - 0x50, *mask)
        self.cdecl(CUT, BLANK, *blank)
        self.cdecl(CUT, FRAME - 0x158, *shore)
        self.fragment(LOOP, LOOP_END)

    def quarters(self, sheet, cell, mask):
        """The four quarters of one picture, for the sheets of sixteen, at `QUARTERS`."""
        self.surface(*sheet)
        self.cpu.mem_write(FRAME - 0x300, bytes(0x340))
        self.cdecl(CUT, VARIANTS[0], *cell)
        self.cdecl(CUT, FRAME - 0x50, *mask)
        self.u32(FRAME - 0xD4, 0)
        self.fragment(0x43B15C, 0x43B338)

    def picture(self):
        return hashlib.sha256(self.cpu.mem_read(cutter.PIXELS, 2 * 64 * 32)).hexdigest()[:16]

    def draw(self, c):
        """A tile through the original's own blocks: the quarters painted, and the pixels."""
        self.surface(64, 32, [UNDER] * 2048)
        w, h = c["size"]
        for address, value, form in ((0x6705A0, w, "<h"), (0x6705A2, h, "<h"), (0x6705A4, w * h // 2, "<h"), (0x6762F8, 0, "<i"),
                                     (0x5DEAA8, TILES, "<I"), (0x607638, 0x8010 if c["flat"] else 0x10, "<H")):
            self.cpu.mem_write(address, struct.pack(form, value))
        tiles = bytearray(6 * w * h // 2)
        for i, (terrain, seen) in enumerate(c["tiles"]):
            tiles[6 * i], tiles[6 * i + 4] = terrain, seen
        self.cpu.mem_write(TILES, bytes(tiles))
        x, y = c["at"]
        terrain = c["tiles"][y * (w // 2) + x // 2][0] & 15
        self.cpu.mem_write(FRAME - 0x300, bytes(0x340))
        self.cpu.mem_write(FRAME + 8, struct.pack("<8i", SURFACE, 0, 0, x, y, c["civ"], c["level"], -1))
        for local, value in ((0x6C, terrain), (0x70, 32), (0x5C, 16), *((k, -1) for k in (0x10, 0xC, 8, 4))):
            self.u32(FRAME - local, value)
        self.painted = []
        # The sea has its coast in another branch; only the unexplored lies over it.
        if terrain != 10:
            self.fragment(GROUND, GROUND_END)
        self.fragment(DARK, DARK_END)
        kinds, dark, variant = ["", "", "", ""], 0, None
        for sprite in self.painted:
            if QUARTERS <= sprite < QUARTERS + 0xDD0:
                kind, k = divmod((sprite - QUARTERS) // 68, 4)
                if kind == UNSEEN:
                    dark |= 1 << k
                else:
                    kinds[k] = "s" if kind == SEA else str(kind)
            else:
                variant, = [v for v, base in enumerate(VARIANTS) if 0 <= sprite - base < 11 * 0x44 and (sprite - base) % 0x44 == 0
                            and (sprite - base) // 0x44 == terrain]
        return terrain, variant, ".".join(kinds), dark, self.picture()


def context(rng, grounds):
    w, h = rng.choice((12, 16)), rng.choice((10, 14))
    few = rng.sample(range(grounds), rng.randrange(2, 5)) + [10] * rng.randrange(2)
    y = rng.choice((0, h - 1)) if rng.random() < 0.25 else rng.randrange(h)
    x = (rng.choice((0, w // 2 - 1)) if rng.random() < 0.3 else rng.randrange(w // 2)) * 2 + y % 2
    civ = rng.randrange(1, 8)
    dim = rng.choice((0, 0, 0.3, 0.6))
    seen = lambda: 0xFF & ~(1 << civ) if rng.random() < dim else 1 << civ | rng.randrange(256)
    return {"size": (w, h), "flat": rng.random() < 0.4, "at": (x, y), "civ": civ, "level": rng.choice((0, 0, 0, 0, 0, 1, -3, -4, -5)),
            "tiles": [(rng.choice(few) | rng.choice((0, 0, 0x40, 0x80)), seen()) for _ in range(w * h // 2)]}


HEADER = """# tools/ground_edges_check.py: a tile a line, painted by civ2.bak from the installed Terrain1 of the folder named.
# tile: folder(spaces as _) size(columns twice over x rows) flat x,y level(of zoom, 0 the usual) grounds(a hexadecimal digit a
# tile, row by row) unseen(1 for each tile the civ does not know)
# -> ground variant(- for the sea, which has another branch) quarters(NE.SE.SW.NW: the neighbour's ground, s the sea, empty none)
# dark(NE 1, SE 2, SW 4, NW 8: unexplored) hash(of the 64 x 32 pixels in 15-bit colour, 1234 where nothing is painted)
# sixteen: folder ground variant quarters dark -> hash, a tile of ToTPP's sheet; the choice of the quarters is the probe's own
"""


def build():
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    lines, seen, sheets = [], Counter(), {}
    for name in SHEETS:
        path, = [p for p in (home / name).iterdir() if p.name.lower() == "terrain1.bmp"]
        sheet = read_sheet(path)
        sheets[name] = hashlib.sha256(path.read_bytes()).hexdigest()
        o, rng, folder = Original(binary), random.Random(f"ground edges {name}"), name.replace(" ", "_")
        if sheet[1] < 600:
            o.load(sheet, 11)
            pictures = o.heap
            for _ in range(TILES_A_SHEET):
                c = context(rng, 11)
                o.heap = pictures
                terrain, variant, kinds, dark, pixels = o.draw(c)
                grounds = "".join(f"{t & 15:x}" for t, _ in c["tiles"])
                unseen = "".join(str(1 - (s >> c["civ"] & 1)) for _, s in c["tiles"])
                lines.append(f"tile: {folder} {c['size'][0]}x{c['size'][1]} {int(c['flat'])} {c['at'][0]},{c['at'][1]} {c['level']} {grounds} {unseen}"
                             f" -> {terrain} {'-' if variant is None else variant} {kinds} {dark} {pixels}")
                seen["tiles"] += 1
                seen["tiles with a soft edge"] += kinds != "..."
                seen["tiles at the unexplored"] += dark != 0
            continue
        mask, blank, shore = o.cells(16)
        for _ in range(TILES_A_SHEET):
            ground, variant = rng.choice([t for t in range(16) if t != 10]), rng.randrange(3)
            kinds = [rng.choice(["", "s", *(str(t) for t in range(16) if t not in (10, ground))]) for _ in range(4)]
            dark = rng.choice((0, 0, rng.randrange(1, 16)))
            o.heap = cutter.HEAP
            made = []
            for kind in [*kinds, *(("dark",) if dark else ())]:
                if kind:
                    cell = shore if kind == "s" else blank if kind == "dark" else (1, 1 + 33 * int(kind))
                    o.quarters(sheet, cell, mask)
                    made.append(bytes(o.cpu.mem_read(QUARTERS, 4 * 68)))
                else:
                    made.append(None)
            o.surface(*sheet)
            o.cdecl(CUT, SPARE, 1 + 65 * variant, 1 + 33 * ground)
            o.surface(64, 32, [UNDER] * 2048)
            o.cdecl(BLIT, FRAME, SURFACE, 0, 0, this=SPARE)
            parts = [(made[k], k) for k in range(4) if made[k]] + [(made[4], k) for k in range(4) if dark >> k & 1]
            for four, k in parts:
                o.cpu.mem_write(SPARE + 0x100, four[68 * k:68 * k + 68])
                o.cdecl(BLIT, FRAME, SURFACE, 32 if k < 2 else 0, 16 if k in (1, 2) else 0, this=SPARE + 0x100)
            lines.append(f"sixteen: {folder} {ground} {variant} {'.'.join(kinds)} {dark} -> {o.picture()}")
            seen["tiles of a sheet of sixteen"] += 1
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "native probe", "command": "python3 tools/ground_edges_check.py --check",
              "binary_sha256": hashlib.sha256(binary).hexdigest(), "sheets_sha256": sheets, "seen": dict(seen),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    return text, json.dumps(report, indent=2) + "\n"


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    text, report = build()
    print(json.loads(report)["seen"])
    if a.write:
        VECTORS.write_text(text)
        REPORT.write_text(report)
    elif a.check and (VECTORS.read_text(), REPORT.read_text()) != (text, report):
        sys.exit("the evidence differs")


if __name__ == "__main__":
    main()
