#!/usr/bin/env python3
"""Original map helpers of the start-position search (#566), executed whole from the unpatched
civ2.bak under Unicorn: the tile accessor 0x56fff0 with its bounds test 0x4030f0 and every
routine built on it.

* ``quality`` 0x5703be (x, y): the tile's byte +2 >> 5 (0x57024c), else its fertility, byte
  +5 & 0xf (0x570390), raised to at least 8 when not 0.
* ``landmass`` 0x5701d1, ``ocean`` 0x57012c (terrain 0x5700ff == 10), ``terrain`` 0x5700ff,
  ``qbits`` 0x57024c, ``fertility`` 0x570390.
* ``owner`` 0x570169 (byte +5 >> 4, 0xf and an outside tile read -1), ``cityowner`` 0x57042e
  (a city tile only: byte +1 & 0xc2 == 2), ``unitowner`` 0x57054f (byte +1 & 1), ``siteb``
  0x570599 (the first of the two that is not negative).
* ``sitec`` 0x5706e4 (the per-map, per-terrain table 0x66f8c6 holds -2) and ``hut`` 0x57093f (the
  goody-hut tile test: inside the map, not ocean, unowned, not table -2, the map's bit in the
  byte 0x5f5ed6, and the seed pattern of ``placement::hut_hash``).
* ``nearest`` 0x42fffc(x, y, -1, -1, -1) = 0x435dd0 over all civs: the slot of the nearest live
  city on the active map (a tie goes to the higher slot) and the distance it leaves in 0x5e6f70
  (9999 when none).
* ``bounds`` 0x4030f0.

Every case is a seed: ``Lcg`` draws the query (kind, x, y, map), the world (the map size words, the
active map, the tile records of the five buffers: the active map's 0x5deaa8 and the four
0x6762e8 entries, the outside tile 0x672860, the terrain table, the map bit, the seed words) and,
for ``nearest``, the cities; the Rust replay draws the same numbers in the same order. Run
unchanged: the helpers and the distance 0x566dad. Nothing is replaced. The vectors hold synthetic
numbers only.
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

CUR_MAP, MAP_W, MAP_H = sc.CUR_MAP, sc.MAP_W, 0x6705A2
ACTIVE_PTR, MAP_PTRS, DUMMY = 0x5DEAA8, 0x6762E8, 0x672860
LANDING, MASK, SEED_ACTIVE, SEED_MAPS = 0x66F8C6, 0x5F5ED6, 0x6705A8, 0x670518
NEAREST_DISTANCE = 0x5E6F70
BUFFER, BUFFER_STEP = 0x700000, 0x10000  # the active tiles, then maps 0..3
CITIES, CITY_COUNT = sc.CITIES, sc.CITY_COUNT

#: kind -> (entry address, arguments: "xy" or "xym" or "xy1" for the active map)
KINDS = [
    ("quality", 0x5703BE), ("landmass", 0x5701D1), ("ocean", 0x57012C), ("hut", 0x57093F),
    ("siteb", 0x570599), ("sitec", 0x5706E4), ("owner", 0x570169), ("cityowner", 0x57042E),
    ("unitowner", 0x57054F), ("fertility", 0x570390), ("qbits", 0x57024C),
    ("terrain", 0x5700FF), ("bounds", 0x4030F0), ("nearest", 0x42FFFC),
]
#: the draw table of a case: which kind a draw selects (hut is likelier: its pattern is rare)
PICK = [0, 1, 2, 3, 3, 3, 3, 3, 3, 4, 4, 4, 5, 6, 7, 7, 8, 8, 9, 10, 11, 12, 13, 13]
LOW_BYTE = {"terrain", "sitec"}


class Lcg:
    """The case generator both this probe and the Rust replay use (seed -> the whole case)."""

    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF

    def next(self):
        self.x = (self.x * 1664525 + 1013904223) & 0xFFFFFFFF
        return self.x >> 16

    def below(self, n):
        return self.next() % n


def tile_record(g):
    t = 10 if g.below(8) == 0 else g.below(16)
    terrain = t | (g.below(4) << 6)
    flags = (0x01, 0x02, 0x02, 0x03, 0x42, 0xC2, 0x82, 0x22)[g.below(8)] if g.below(2) \
        else g.below(256)
    site = g.below(32) if g.below(3) == 0 else g.below(256)
    landmass = g.below(256)
    seen = g.below(256)
    last = (0xF0 | g.below(16)) if g.below(2) == 0 else g.below(256)
    if g.below(4) == 0:
        last &= 0xF0
    return bytes([terrain, flags, site, landmass, seen, last])


def hut_need(x, y):
    """The low five bits a seed word must have for the hut pattern at (x, y)."""
    a = (x + y) >> 1
    b = x - a
    return ((a & 3) + 4 * (b & 3) - 13 * (b >> 2) - 11 * (a >> 2) - 8) & 31


def random_case(seed):
    g = Lcg(seed)
    kind = PICK[g.below(len(PICK))]
    w = 2 * (2 + g.below(7))
    h = 2 + g.below(7)
    edge = g.below(8) == 0
    x = g.below(w + 5) - 2 if edge else g.below(w)
    y = g.below(h + 5) - 2 if edge else g.below(h)
    map_ = g.below(4)
    active = g.below(4)
    dummy = bytes(g.below(256) for _ in range(6))
    mask = g.below(256)
    if g.below(8) != 0:
        mask |= 1 << map_
    fix = g.below(4) != 0
    seed_active = (g.below(2048) << 5) | (hut_need(x, y) if fix else g.below(32))
    seeds = [(g.below(2048) << 5) | (hut_need(x, y) if fix else g.below(32)) for _ in range(4)]
    landing = [[0xFE if g.below(4) == 0 else g.below(256) for _ in range(16)] for _ in range(4)]
    count = h * (w // 2) + w // 2 + 2
    buffers = [b"".join(tile_record(g) for _ in range(count)) for _ in range(5)]
    cities = []
    flat = False
    if kind == 13:
        flat = g.below(3) == 0
        for _ in range(g.below(7)):
            cx = g.below(w)
            cy = g.below(h)
            cmap = active if g.below(3) else active ^ 1
            cities.append((cx, cy, cmap, g.below(5) != 0))
    return {"seed": seed, "kind": kind, "w": w, "h": h, "x": x, "y": y, "map": map_,
            "active": active, "dummy": dummy, "mask": mask, "seed_active": seed_active,
            "seeds": seeds, "landing": landing, "buffers": buffers, "cities": cities,
            "flat": flat}


class Original(sc.Original):
    FIRST_STOP = 3

    def setup(self, c):
        self.reset()
        self.w(CUR_MAP, c["active"], "<i")
        self.w(MAP_W, c["w"], "<h")
        self.w(MAP_H, c["h"], "<h")
        self.w(sc.GAME_FLAGS, 0x8000 if c["flat"] else 0, "<H")
        self.w(ACTIVE_PTR, BUFFER, "<I")
        for m in range(4):
            self.w(MAP_PTRS + 4 * m, BUFFER + BUFFER_STEP * (m + 1), "<I")
        for i, data in enumerate(c["buffers"]):
            self.cpu.mem_write(BUFFER + BUFFER_STEP * i, data)
        self.cpu.mem_write(DUMMY, c["dummy"])
        for m in range(4):
            for t in range(16):
                self.w(LANDING + 792 * m + 24 * t, c["landing"][m][t], "<B")
            self.w(SEED_MAPS + 36 * m, c["seeds"][m], "<H")
        self.w(MASK, c["mask"], "<B")
        self.w(SEED_ACTIVE, c["seed_active"], "<H")
        if c["kind"] == 13:
            self.cpu.mem_write(CITIES, bytes(92 * 8))
            for slot, (cx, cy, cmap, live) in enumerate(c["cities"]):
                rec = bytearray(92)
                struct.pack_into("<hhh", rec, 0, cx, cy, cmap)
                struct.pack_into("<I", rec, 0x56, 1000 + slot if live else 0)
                self.cpu.mem_write(CITIES + 92 * slot, bytes(rec))
            self.w(CITY_COUNT, len(c["cities"]), "<h")

    def run_case(self, c):
        self.setup(c)
        name, entry = KINDS[c["kind"]]
        x, y, m = c["x"], c["y"], c["map"]
        if name in ("quality", "bounds"):
            args = (x, y)
        elif name == "nearest":
            args = (x, y, -1, -1, -1)
        else:
            args = (x, y, m)
        self.call(entry, *args)
        eax = self.cpu.reg_read(self.ax)
        value = eax & 0xFF if name in LOW_BYTE else struct.unpack("<i", struct.pack("<I", eax))[0]
        if name == "nearest":
            return value, self.r(NEAREST_DISTANCE, "<i")
        return value, None


def encode(c, out):
    name = KINDS[c["kind"]][0]
    value, distance = out
    tail = f"{value}" if distance is None else f"{value} {distance}"
    return f"{c['seed']} {name} {c['x']} {c['y']} {c['map']} -> {tail}"


HEADER = ("# seed kind x y map -> result (nearest: slot distance); the seed draws the whole world "
          "(Lcg of tools/site_helpers_check.py, replayed draw for draw by engine::site)\n")


def run(binary, count, seed0=9100):
    o = Original(binary)
    return [encode(c, o.run_case(c)) for c in (random_case(seed0 + i) for i in range(count))]


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    lines = run(binary, a.count)
    text = HEADER + "\n".join(lines) + "\n"
    kinds = {}
    for line in lines:
        kinds[line.split()[1]] = kinds.get(line.split()[1], 0) + 1
    hut_yes = sum(1 for line in lines if line.split()[1] == "hut" and line.endswith("-> 1"))
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x56fff0/0x4030f0 and the map helpers of the start-position search",
              "cases": a.count, "by_kind": kinds, "hut_accepted": hut_yes,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
