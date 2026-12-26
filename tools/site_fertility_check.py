#!/usr/bin/env python3
"""The original's site values (#117, goal row 3), executed from the unpatched civ2.bak under Unicorn.

* ``map`` 0x40328f: the pass that ends a map's making (its only callers are 0x404c1a and 0x405e65). It gives
  every plains and grassland tile a fertility of 8..15 (byte +5, low nibble) from the 21 tiles of a
  city radius, every other tile 0, sets the owner nibble to none and counts the plains and
  grassland of each landmass (word 0x61bcaa + 40 * landmass).
* ``found`` 0x4326d7(city): a founding's writes, called by create_city at 0x43334e. Bit 8 of the
  fertility goes on the 45 tiles, the site bits (byte +2 >> 5) of the first 21 become the owner.
* ``work`` 0x4c2b1f(city, tile, 1): the yield of a worked tile. The worker assignment 0x4c2c14 calls it
  with the last argument 1 for each tile it gives a citizen (and 0 for each it only looks at): the site bits become
  the city's owner, and so does the tile's owner where no city and no unit stands.
* ``take`` 0x53dc97..0x53dd54, inside the capture routine 0x53c765: the 21 tiles' site bits
  become the captor.

Every case is a seed: ``Lcg`` draws the map and the arguments, and the Rust replay (engine::fertility) draws
the same numbers. Replaced: the map selector 0x56e2c3 and the network's begin and end 0x571972/0x5719c8
(they return 0). Everything else runs unchanged. The vectors hold synthetic maps and numbers only.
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
from site_helpers_check import Lcg  # noqa: E402

ACTIVE_PTR, MAP_W, MAP_H, AREA = 0x5DEAA8, 0x6705A0, 0x6705A2, 0x6705A4
SEED, TERRAIN, LANDMASS = 0x6705A8, 0x5D11F0, 0x61BCA8
BUFFER, CITIES, CITY_COUNT = 0xA00000, 0x5FD150, 0x607668
SELECT, NET_BEGIN, NET_END = 0x56E2C3, 0x571972, 0x5719C8
KINDS = ("found", "work", "take")
#: food, shields, trade, irrigation and mining results of a case's 22 terrain rows
FIELDS = (2, 3, 4, 6, 7)


def terrain_table(g):
    """22 rows (11 terrains, their first specials) of the five fields the pass reads."""
    top = 1 + g.below(4)
    return [[g.below(top + 1), g.below(top), g.below(top)] +
            [(-2, -1, g.below(11))[g.below(3)] for _ in range(2)] for _ in range(22)]


def random_map(g, w, h, wild):
    """Tile records; `wild` fills every byte, else a map as it stands before the pass."""
    land = 1 + g.below(6)
    out = bytearray()
    for _ in range(w // 2 * h):
        terrain = g.below(11) if g.below(6) >= land // 2 else 1 + g.below(2)
        terrain |= (0x80 if g.below(4) == 0 else 0) | (0x40 if g.below(9) == 0 else 0)
        if wild:
            out += bytes([terrain] + [g.below(256) for _ in range(5)])
        else:
            out += bytes([terrain, 0, 0, g.below(64), 0, g.below(256)])
    return bytes(out)


def map_case(seed):
    g = Lcg(seed)
    w, h = 2 * (6 + g.below(20)), 8 + g.below(24)
    return {"w": w, "h": h, "flat": g.below(3) == 0, "resources": g.below(65536),
            "table": terrain_table(g), "tiles": random_map(g, w, h, False)}


def claim_case(seed):
    g = Lcg(seed)
    kind = KINDS[g.below(3)]
    w, h = 2 * (5 + g.below(8)), 6 + g.below(12)
    y = g.below(h)
    c = {"kind": kind, "w": w, "h": h, "flat": g.below(3) == 0, "resources": 0,
         "x": 2 * g.below(w // 2) + (y & 1), "y": y, "civ": g.below(8), "tile": g.below(21)}
    c["tiles"] = random_map(g, w, h, True)
    return c


class Original(sc.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.mem_map(0xA00000, 0x200000)
        for address in (SELECT, NET_BEGIN, NET_END):
            self.cpu.hook_add(UC_HOOK_CODE, self._answer0, begin=address, end=address)
        self.cpu.ctl_flush_tb()

    def _answer0(self, cpu, _address, _size, _):
        esp = cpu.reg_read(self.sp)
        cpu.reg_write(self.ax, 0)
        cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])
        cpu.reg_write(self.sp, esp + 4)

    def call(self, routine, *args):
        """The base harness's call without its limit of three million instructions."""
        self.items, self.greyed, self.calls, self.dispatched = [], [], [], []
        self.stopped, self.draws_used = None, 0
        frame = struct.pack("<I", sc.SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(routine, sc.SENTINEL)
        assert self.stopped is None and self.cpu.reg_read(self.ip) == sc.SENTINEL

    def world(self, c):
        self.reset()
        self.w(ACTIVE_PTR, BUFFER, "<I")
        self.w(MAP_W, c["w"], "<h")
        self.w(MAP_H, c["h"], "<h")
        self.w(AREA, c["w"] // 2 * c["h"], "<h")
        self.w(SEED, c["resources"], "<H")
        self.w(sc.GAME_FLAGS, 0x8000 if c["flat"] else 0, "<H")
        for t, row in enumerate(c.get("table", ())):
            for field, value in zip(FIELDS, row):
                self.w(TERRAIN + 24 * t + field, value, "<b")
        self.cpu.mem_write(BUFFER, c["tiles"])

    def tiles(self, c):
        return bytes(self.cpu.mem_read(BUFFER, len(c["tiles"])))

    def make_map(self, c):
        """The tiles after 0x40328f, and the 256 landmass words."""
        self.world(c)
        self.w(LANDMASS + 2, 77, "<h")  # the pass clears the words first
        self.call(0x40328F)
        words = [self.r(LANDMASS + 40 * i + 2, "<h") for i in range(256)]
        return self.tiles(c), words

    def claim(self, c):
        self.world(c)
        record = bytearray(92)
        struct.pack_into("<hhh", record, 0, c["x"], c["y"], 0)
        record[10], record[9] = c["civ"], 3
        struct.pack_into("<I", record, 0x56, 1)
        self.cpu.mem_write(CITIES, bytes(record))
        self.w(CITY_COUNT, 1, "<h")
        if c["kind"] == "found":
            self.call(0x4326D7, 0)
        elif c["kind"] == "work":
            self.call(0x4C2B1F, 0, c["tile"], 1)
        else:
            ebp = 0x10C000
            self.w(ebp + 0xC, c["civ"], "<i")
            self.w(ebp - 0x720, c["x"], "<i")
            self.w(ebp - 0x72C, c["y"], "<i")
            self.cpu.reg_write(self.bp, ebp)
            self.cpu.reg_write(self.sp, ebp - 0x900)
            self.cpu.emu_start(0x53DC97, 0x53DD54, count=100_000)
            assert self.cpu.reg_read(self.ip) == 0x53DD54
        return self.tiles(c)


def digest(tiles):
    """FNV-1a over the bytes +0, +1, +2, +3 and +5: byte +4, what each civ sees, is not a site value."""
    h = 0xCBF29CE484222325
    for i, b in enumerate(tiles):
        if i % 6 != 4:
            h = ((h ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


HEADER = ("# tools/site_fertility_check.py: the seed draws the whole case, replayed draw for draw by "
          "engine::fertility\n")


def map_lines(o, count, seed0):
    lines, stats = [], [0] * 16
    for seed in range(seed0, seed0 + count):
        c = map_case(seed)
        tiles, words = o.make_map(c)
        assert all(b >> 4 == 0xF for b in tiles[5::6])
        for b in tiles[5::6]:
            stats[b & 15] += 1
        land = ",".join(f"{i}:{n}" for i, n in enumerate(words) if n) or "-"
        lines.append(f"{seed} {''.join(f'{b & 15:x}' for b in tiles[5::6])} {land}")
    return lines, stats


def claim_lines(o, count, seed0):
    lines, kinds = [], dict.fromkeys(KINDS, 0)
    for seed in range(seed0, seed0 + count):
        c = claim_case(seed)
        kinds[c["kind"]] += 1
        lines.append(f"{seed} {c['kind']} {digest(o.claim(c)):016x}")
    return lines, kinds


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--maps", type=int, default=60)
    p.add_argument("--claims", type=int, default=4500)
    p.add_argument("--out", type=Path, help="write the report and both vector files here")
    p.add_argument("--check", type=Path, help="fail unless the files here regenerate")
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    o = Original(binary)
    maps, stats = map_lines(o, a.maps, 1)
    claims, kinds = claim_lines(o, a.claims, 1)
    texts = {"site-fertility-vectors.txt": HEADER + "# seed nibbles landmass:plains-and-grassland\n"
             + "\n".join(maps) + "\n",
             "site-claims-vectors.txt": HEADER + "# seed kind digest\n" + "\n".join(claims) + "\n"}
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": {"map": "0x40328f", "found": "0x4326d7", "work": "0x4c2b1f",
                           "take": "0x53dc97..0x53dd54"},
              "maps": a.maps, "tiles": sum(stats), "tiles_by_fertility": stats,
              "claims": a.claims, "claims_by_kind": kinds,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": {n: hashlib.sha256(t.encode()).hexdigest() for n, t in texts.items()}}
    texts["site-fertility.json"] = json.dumps(report, indent=2) + "\n"
    if a.out:
        for name, text in texts.items():
            (a.out / name).write_text(text)
    if a.check:
        for name, text in texts.items():
            if (a.check / name).read_text() != text:
                sys.exit(f"{name} does not regenerate")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
