#!/usr/bin/env python3
"""The tables part of the original's turn-start strategy pass (track E3, #117): `0x5063c6..0x50841e` of `0x505df1(civ)`, and the
humans' wonder counts `0x473ac9`.

Executes the unpatched `civ2.bak` under Unicorn on synthetic 12x12 wrapping or flat worlds. Each part of the pass is entered at its
first address from a frame filled with a sentinel, holding only the locals the preceding part leaves, and stopped at the next part:

* `clear`    `0x5063c6..0x506758`: wonders per group, the cleared tables, the founding notes counted per landmass;
* `founders` `0x506758..0x5069d9`: the marks of the civ's units, its settlers without a home;
* `units`    `0x5069d9..0x5073fc`: the type counts, military units and strength, notes, orders, settlers and caravans with a home;
* `cities`   `0x5073fc..0x507957`: city counts, sizes, notes on cities;
* `lands`    `0x507957..0x50840f`: marks and policy per landmass;
* `whole`    `0x5063c6..0x50840f`: the five in sequence, on their own data;
* `round`    `0x473ac9()`: the human civs' fewest and most wonders per group.

The outcome is **every byte that changed** in the program's image `0x400000..0x800000` (but the two scratch globals `0x5e6f70` and
`0x6673f4`, results of the nearest-city and neighbour searches), and in the four frame variables that pass from part to part. One callee
is replaced: the production chooser `0x434d81`, recorded as an ask and answered 0. Everything else runs natively, the AI-note writer
`0x4796d0` with its go-to orders included. The moves left of each unit (`0x568f99`) are taken natively before the run, as an input.
The contexts have one map and no network game. The vectors hold synthetic maps and numbers only.
"""

import argparse
import collections
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sea_transport_check as sea  # noqa: E402

W = H = 12
STRIDE = 3348
CIV, UNITS, CITIES, TYPES = 0x5F68A0, 0x607C58, 0x5FD150, 0x5F4700
FRAME = 0x10E000
IMAGE, SIZE = 0x400000, 0x400000
CHOOSER, MOVES_LEFT, ROUND = 0x434D81, 0x568F99, 0x473AC9
SCRATCH = set(range(0x5E6F70, 0x5E6F74)) | set(range(0x6673F4, 0x6673F8))
SETTLERS, FOUNDERS, SITES, LAND_CITIES = 0x444, 0x850, 0x440, 0x18
LAND = 0x880
PARTS = {
    "clear": (0x5063C6, 0x506758),
    "founders": (0x506758, 0x5069D9),
    "units": (0x5069D9, 0x5073FC),
    "cities": (0x5073FC, 0x507957),
    "lands": (0x507957, 0x50840F),
    "whole": (0x5063C6, 0x50840F),
}
# The civ tables: name, offset in the civ record, entry size, entries.
TABLES = {
    "wonders": (0x1F, 1, 4), "military_units": (0x6E, 2, 1), "ships": (0x72, 2, 1), "attack_defence": (0x76, 2, 1),
    "attack": (0x78, 2, 1), "types": (0xE0, 1, 80), "building": (0x180, 1, 80), "military": (0x1D0, 2, 256),
    "strength": (0x3D0, 2, 256), "counts": (0x5D0, 1, 256), "sizes": (0x6D0, 1, 256), "caravans": (0x7D0, 1, 256),
    "marks": (0x8D0, 1, 256), "policy": (0x9D0, 1, 256), "cities": (0x70, 2, 1), "population": (0x74, 2, 1), "civ_flags": (0, 2, 1),
}
NOTES = 0xB12


class Original(sea.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.asks = []
        self.cpu.hook_add(UC_HOOK_CODE, self._ask, begin=CHOOSER, end=CHOOSER)
        self.edges = None
        # Unicorn keeps blocks translated before a hook was added: drop them.
        self.cpu.ctl_flush_tb()

    def _ask(self, cpu, _address, _size, _):
        city, code = struct.unpack("<ii", cpu.mem_read(cpu.reg_read(self.sp) + 4, 8))
        assert code == 99
        self.asks.append(f"{self.r(FRAME - LAND, '<i')}:{city}")
        self._return(cpu, 0)

    def census(self):
        """Record the blocks entered inside the pass (and `0x473ac9`), for the branch census."""
        from unicorn import UC_HOOK_BLOCK
        self.edges = collections.Counter()

        # An edge is (end of the previous block in the range, start of this one): for a conditional jump, its own two sides.
        self.last = 0

        def block(_cpu, address, size, _):
            self.edges[(self.last, address)] += 1
            self.last = address + size
        for low, high in ((0x5063C6, 0x50841E), (ROUND, 0x473BBD)):
            self.cpu.hook_add(UC_HOOK_BLOCK, block, begin=low, end=high)
        self.cpu.ctl_flush_tb()

    def image(self):
        return bytes(self.cpu.mem_read(IMAGE, SIZE))

    def frame(self):
        spans = ((SETTLERS, 4), (FOUNDERS, 1024), (SITES, 1024), (LAND_CITIES, 4))
        return {FRAME - off: bytes(self.cpu.mem_read(FRAME - off, n)) for off, n in spans}

    def run_range(self, start, stop, civ):
        from unicorn.x86_const import UC_X86_REG_EBP
        self.cpu.reg_write(UC_X86_REG_EBP, FRAME)
        self.w(FRAME + 8, civ, "<i")
        self.cpu.reg_write(self.sp, FRAME - 0x970 - 12)
        # The stop address is compiled into the translated blocks: drop those of a run with another stop.
        self.cpu.ctl_flush_tb()
        self.cpu.emu_start(start, stop, count=5_000_000)
        assert self.cpu.reg_read(self.ip) == stop, hex(self.cpu.reg_read(self.ip))


def changed(before, after, base):
    out = {}
    step = 4096
    for at in range(0, len(before), step):
        if before[at:at + step] != after[at:at + step]:
            for i in range(at, min(at + step, len(before))):
                if before[i] != after[i]:
                    out[base + i] = after[i]
    return out


def runs(diff):
    out, last = [], None
    for at in sorted(diff):
        if last is not None and at == last + 1:
            out[-1][1].append(diff[at])
        else:
            out.append((at, bytearray([diff[at]])))
        last = at
    return "+".join(f"{at:x}:{bytes(b).hex()}" for at, b in out) or "-"


def tiles_on_map():
    return [(x, y) for y in range(H) for x in range(y & 1, W, 2)]


def random_case(rng, part):
    c = {"part": part}
    civ = c["civ"] = 0 if rng.random() < 0.06 else rng.randrange(1, 8)
    c["human"] = rng.choice((0, 0, 0xFE, 0x02, 1 << civ, rng.randrange(256), rng.randrange(256)))
    c["active"] = civ if rng.random() < 0.8 else rng.randrange(8)
    c["game"] = (0x10 if rng.random() < 0.7 else 0) | (0x8000 if rng.random() < 0.2 else 0)
    c["options"] = (0x80 if rng.random() < 0.5 else 0) | (4 if rng.random() < 0.4 else 0)
    c["scenario"] = rng.randrange(4)
    c["turn"] = rng.choice((0, 1, 20, 40, 41, 50, 100, 149, 150, 151, 200, 201, 300, rng.randrange(400)))
    c["difficulty"] = rng.randrange(6)
    c["strongest"] = rng.choice((civ, *range(1, 8)))
    c["leader"] = rng.randrange(21)
    c["expansion"] = rng.choice((-1, 0, 1, -1, 0, 1, -3, 3))
    # The civ's own words and attitudes; the other rows, which the pass must not read, are fixed and different.
    c["treaty"] = [rng.choice((0, 1, 1, 1, 2, 3, 4, 5, 8, 9, 0x20, 0x21, 0x24, 0x28, 0x2000, 0x2001, 0x2002, 0x2008, 0x200F,
                               rng.randrange(1 << 14))) for _ in range(8)]
    c["attitude"] = [rng.choice((0, 49, 50, 51, 100, rng.randrange(256))) for _ in range(8)]
    c["government"] = [rng.choice((0, 1, 2, 3, 4, 5, 6)) for _ in range(8)]
    c["techs"] = [[rng.randrange(256) if rng.random() < 0.15 else 0 for _ in range(13)] for _ in range(8)]
    for k in range(8):
        if rng.random() < 0.6:
            c["techs"][k][5] |= 0x40
    lands = c["lands"] = rng.sample([1, 2, 3, 4, 0, 254, 255, rng.randrange(5, 254)], rng.choice((2, 3, 4)))
    c["records"] = {l: (rng.choice((0, 1, 5, 12, 30, 60, 200, -1)), rng.choice((0, 2, 8, 9, 10, 15, 16, 17, 23, 50, 100, -1)))
                    for l in range(256) if l in lands or rng.random() < 0.01}
    ocean = rng.choice((0.1, 0.25, 0.5))
    tiles = {}
    for t in tiles_on_map():
        tiles[t] = [sea.OCEAN if rng.random() < ocean else rng.randrange(10), rng.choice((0, 0, 0x10, 0x40, 0x84)),
                    rng.choice(lands), 0xF if rng.random() < 0.6 else rng.randrange(8)]
        if rng.random() < 0.15:
            tiles[t][1] |= 1
        if rng.random() < 0.1:
            tiles[t][0] |= rng.choice((0x40, 0x80))
    c["tiles"] = tiles
    c["types"] = [(rng.choice((0, 0, 0, 1, 2)), rng.choice((0, 0, 1, 2, 4, 8, 20, 98, 99, 127, 200)), rng.choice((0, 1, 2, 5, 9, 130)),
                   rng.choice((1, 1, 2, 3, 12, 13, 25)), rng.choice((0, 1, 2, 3, 4, 4, 5, 5, 5, 5, 6, 7, 7, 8, 13)),
                   rng.choice((0, 0, 0x20, 0x20, 0x10, 0xDF)), rng.choice((3, 6, 9))) for _ in range(12)]
    spots = rng.sample(sorted(tiles), 9)
    c["cities"] = []
    for i in range(rng.choice((0, 1, 3, 5, 7)) if part != "lands" else rng.choice((0, 2, 4))):
        at = spots[i]
        owner = civ if rng.random() < 0.5 else rng.randrange(8)
        dead = rng.random() < 0.1
        if not dead:
            if rng.random() < 0.9:
                tiles[at][0] = rng.randrange(10)
            tiles[at][1] = 2 | (tiles[at][1] & ~1) | (rng.random() < 0.5)
            tiles[at][3] = owner if rng.random() < 0.95 else 0xF
        if rng.random() < 0.04:
            at = (-200, at[1])
        c["cities"].append({"at": at, "owner": owner, "size": rng.choice((1, 3, 8, 12, 40, 127, 128, 200)), "live": not dead,
                            "flags": rng.choice((0, 0, 0x40, 0x1000, 0x1040, 1)), "known": rng.randrange(256),
                            "walls": rng.choice((0, 0, 1, 0xFE, 0xFF)), "building": rng.choice((-39, -1, 0, 1, 5, 79, -128))})
    live = [i for i, k in enumerate(c["cities"]) if k["live"]]
    c["wonders"] = [rng.choice((-1, -2, *live, *live, *live)) for _ in range(28)]
    c["expiry"] = [-1 if rng.random() < 0.7 else rng.randrange(89) for _ in range(28)]
    c["units"] = []
    if part in ("founders", "units", "whole"):
        for _ in range(rng.choice((2, 6, 12, 20))):
            at = rng.choice(spots) if rng.random() < 0.6 else rng.choice(sorted(tiles))
            u = {"type": rng.randrange(12), "owner": civ if rng.random() < 0.75 else rng.randrange(8), "live": rng.random() < 0.95,
                 "flags": rng.randrange(1 << 16) if rng.random() < 0.3 else rng.choice((0, 0x100, 0x200, 0x80, 0x380, 0x2000)),
                 "seen": rng.randrange(256), "damage": rng.choice((0, 0, 5, 9, 10, 15, 20, 60, 130, 200)),
                 "spent": rng.choice((0, 0, 1, 3, 9)), "orders": rng.choice((0xFF, 0xFF, 0xFF, 0, 1, 2, 3, 3, 5, 0x0C, 0x0F, 0x10, 0x1B, 0x80)),
                 "home": rng.choice((0xFF, 0xFF, *range(len(c["cities"])), *range(len(c["cities"]))))}
            u["at"] = at if rng.random() < 0.95 else (rng.choice((-1, -2)), at[1])
            u["word"] = rng.choice(((-1, -1), (7, 5), (3, 3))) if u["orders"] != 3 else (rng.choice((-1, 4)), -1)
            c["units"].append(u)
            if u["live"] and u["at"] == at and rng.random() < 0.9:
                tiles[at][1] |= 1
                if not tiles[at][1] & 2:
                    tiles[at][3] = u["owner"]
    if c["units"] and rng.random() < 0.2:
        # A damaged foreign ship in sight, near the civ's units of role 2 on the same landmass byte: the note sends them there.
        c["human"] &= ~(1 << civ)
        c["active"], c["game"] = civ, c["game"] | 0x10
        at = rng.choice([t for t in sorted(tiles) if not tiles[t][1] & 2])
        tiles[at][0] = sea.OCEAN
        k = rng.randrange(12)
        c["types"][k] = (rng.choice((0, 2)), 4, 2, 1, 2, 0, 9)
        near = [t for t in sorted(tiles) if abs(t[0] - at[0]) <= 3 and abs(t[1] - at[1]) <= 3]
        for u in c["units"]:
            if u["owner"] != civ:
                u.update(at=at, seen=0xFF, damage=9, live=True)
                c["treaty"][u["owner"]] &= ~6
            elif rng.random() < 0.7:
                u.update(at=rng.choice(near), type=k, spent=rng.choice((0, 0, 3, 5, 9)))
                tiles[u["at"]][2] = tiles[at][2]
    # Notes: a share of founding notes, on land and ocean, some spent.
    c["notes"] = {}
    for i in range(48):
        if rng.random() < rng.choice((0.1, 0.5)):
            at = rng.choice(spots)
            c["notes"][i] = (*at, int(rng.random() < 0.05), rng.choice((0x15, 0x15, 0, 1, 2, -1)), rng.choice((-3, 0, 1, 2, 3, 4, 5, 9)))
    if rng.random() < 0.6:
        order = sorted(c["notes"].values(), key=lambda n: -n[4])
        c["notes"] = dict(enumerate(order))
    # The tables: what the civ's last pass and the other civs' passes left.
    t = c["tables"] = {}

    def put(name, k, i, value):
        if value:
            t[(name, k, i)] = value
    for k in range(8):
        for land in lands:
            put("military", k, land, rng.choice((0, 0, 1, 2, 5, 20, 300)))
            put("strength", k, land, rng.choice((0, 1, 4, 10, 11, 40, 1000, 40000)))
            put("counts", k, land, rng.choice((0, 0, 1, 2, 3, 9, 200)))
        put("cities", k, 0, rng.choice((0, 1, 4, 5, 9)))
    if part != "lands" or rng.random() < 0.5:
        for name, (_, size, n) in TABLES.items():
            for i in {0, n - 1, *rng.sample(range(n), min(n, 2))}:
                if rng.random() < 0.4 and name != "cities":
                    put(name, civ, i, rng.choice((1, 2, 4, 5, 0xFF, 0xFFFE if size == 2 else 0xFE)))
    default = rng.choice((0, 0, 0, 0, 0, 0, 0, 5))
    for i in range(256):
        value = rng.choice((0, 1, 4, 5)) if i in lands else default
        t.pop(("policy", civ, i), None)
        put("policy", civ, i, value)
    if part == "lands" and rng.random() < 0.5:
        # A quiet landmass, at the edge of full by its units or by its cities: nothing else decides the policy there.
        land = rng.choice([l for l in lands if 0 < l < 255] or [7])
        c["treaty"] = [rng.choice((0, 0, 0, 3, 4, 8)) for _ in range(8)]
        c["techs"][civ][5] |= 0x40
        first = c["strongest"]
        c["human"] = c["human"] | 1 << first if rng.random() < 0.6 else c["human"] & ~(1 << first)
        c["turn"] = rng.choice((149, 150, 151, 151, 152, 300))
        t.pop(("cities", first, 0), None)
        put("cities", first, 0, rng.choice((3, 4, 5, 5, 6)))
        for k in range(8):
            for name in ("military", "strength", "counts"):
                t.pop((name, k, land), None)
        t.pop(("marks", civ, land), None)
        rivals = [k for k in range(1, 8) if k != civ and rng.random() < 0.3]
        for k in {civ, *rivals}:
            put("military", k, land, rng.choice((1, 2, 3)))
            put("counts", k, land, rng.choice((0, 1, 2, 3)))
        units, cities = ([t.get((name, k, land), 0) for k in range(8)] for name in ("military", "counts"))
        sums = [v[civ] + sum(v[k] * (2 if k != civ and c["treaty"][k] & 8 else 1) for k in range(1, 8)) for v in (units, cities)]
        if rng.random() < 0.3:
            c["records"][land] = (2 * sums[0] + rng.choice((-1, 0, 0, 1)), 1000)
        else:
            # Around the tiles its cities take: 6 a city, one more in each of two cases, and with no marks the leader's own.
            room = 6 + bool(c["options"] & 4) + (bool(c["human"] >> first & 1) and c["turn"] > 150 and t.get(("cities", first, 0), 0) > 4)
            if not any(not c["treaty"][k] & 8 for k in rivals):
                room += c["expansion"] + 1
            c["records"][land] = (1000, sums[1] * (room + rng.choice((-1, 0, 0, 0, 1))) + rng.choice((1, 1, 2, 2, 3)))
    if part == "lands" and rng.random() < 0.1:
        # A landmass without the civ, where others at peace with it stand, and sometimes one that is not.
        land = rng.choice([l for l in lands if 0 < l < 255] or [7])
        t.pop(("marks", civ, land), None)
        for k in range(8):
            for name in ("military", "strength", "counts"):
                t.pop((name, k, land), None)
        for k in rng.sample([k for k in range(1, 8) if k != civ], rng.choice((1, 2))):
            put("military", k, land, rng.choice((1, 2)))
            put("strength", k, land, rng.choice((1, 4)))
            c["treaty"][k] = rng.choice((4, 5, 5, 0))
            c["human"] &= ~(1 << k)
    c["all_units"] = rng.choice((0, 7, 255))
    # What the preceding part left in the frame.
    c["frame"] = {"settlers": rng.randrange(6), "land_cities": rng.choice((0, 1, 2, 3, 9, 200)),
                  "founders": {l: rng.choice((0, 0, 1, 2, 5)) for l in lands}, "sites": {l: rng.choice((0, 1, 2, 3, 9)) for l in lands}}
    # What a part neither reads nor writes stays empty, to keep the vectors small.
    whole = part == "whole"
    if part in ("clear", "founders"):
        c["treaty"] = [0] * 8
    if part in ("clear", "founders", "units"):
        c["attitude"] = [0] * 8
    if part not in ("clear", "lands", "whole"):
        c["techs"] = [[0] * 13] * 8
    if part not in ("clear", "whole"):
        c["wonders"], c["expiry"] = [-1] * 28, [-1] * 28
    if part in ("founders", "lands"):
        c["notes"] = {}
    if part not in ("lands", "whole"):
        c["records"] = {}
        c["tables"] = {k: v for k, v in t.items() if k[1] == civ and k[0] != "policy" and part != "founders"}
    if not whole and part != "units":
        c["government"] = [0] * 8
    return c


def setup(o, c):
    o.reset()
    o.asks = []
    for address, value, fmt in ((sea.MAP_W, W, "<h"), (sea.MAP_H, H, "<h"), (sea.MAP_AREA, W // 2 * H, "<h"), (sea.CUR_MAP, 0, "<i"),
                                (sea.TILES, sea.TILE_BASE, "<I"), (0x6762E8, sea.TILE_BASE, "<I"), (0x5F5EB8, 3, "<B"),
                                (sea.GAME_FLAGS, c["game"], "<H"),
                                (0x607640, c["options"], "<H"), (0x5F5E50, c["scenario"], "<H"), (sea.TURN, c["turn"], "<h"),
                                (0x607658, c["difficulty"], "<B"), (0x60765B, c["human"], "<B"), (0x607655, c["active"], "<B"),
                                (0x607652, 0, "<B"), (0x607781, c["strongest"], "<B"), (0x607666, len(c["units"]), "<h"),
                                (0x607660, len(c["units"]), "<h"), (sea.CITY_COUNT, len(c["cities"]), "<h"),
                                (0x5F5A98 + 4 * c["civ"], c["all_units"], "<I"), (0x606F49 + 60 * c["leader"], c["expansion"], "<b")):
        o.w(address, value, fmt)
    for t, (b0, b1, land, owner) in c["tiles"].items():
        o.cpu.mem_write(sea.TILE_BASE + (t[1] * W // 2 + t[0] // 2) * 6, bytes((b0, b1, 0, land, 0xFF, owner << 4)))
    o.cpu.mem_write(CIV, bytes(STRIDE * 8))
    for k in range(8):
        base = CIV + STRIDE * k
        o.w(base + 0x0E, c["leader"] if k == c["civ"] else 0, "<h")
        o.w(base + 0x1D, c["government"][k], "<B")
        o.cpu.mem_write(base + 0x60, bytes(c["techs"][k]))
        for j in range(8):
            own = k == c["civ"]
            o.w(base + 0x28 + 4 * j, c["treaty"][j] if own else 0x2000 if k + j & 1 else 8, "<I")
            o.w(base + 0x48 + j, c["attitude"][j] if own else 100 * (k + j & 1), "<B")
        o.cpu.mem_write(base + NOTES, struct.pack("<hhhbb", 0, 0, 0, -1, 0) * 48)
    for (name, k, i), value in c["tables"].items():
        offset, size, _ = TABLES[name]
        o.w(CIV + STRIDE * k + offset + size * i, value, "<B" if size == 1 else "<H")
    for i, note in c["notes"].items():
        o.cpu.mem_write(CIV + STRIDE * c["civ"] + NOTES + 8 * i, struct.pack("<hhhbb", *note))
    for land, (size, open_land) in c["records"].items():
        o.cpu.mem_write(0x61BCA8 + 40 * land, struct.pack("<hh", size, open_land))
    for i, (domain, attack, defence, hits, role, adv, moves) in enumerate(c["types"]):
        rec = bytearray(40)
        rec[9], rec[10], rec[0x0C], rec[0x0D], rec[0x0E], rec[0x12], rec[0x24] = domain, moves, attack, defence, 10 * hits & 255, role, adv
        o.cpu.mem_write(TYPES + 40 * i, bytes(rec))
    for i, k in enumerate(c["cities"]):
        rec = bytearray(92)
        struct.pack_into("<hhhI", rec, 0, *k["at"], 0, k["flags"])
        rec[0x0A], rec[0x0B], rec[0x0E], rec[0x37], rec[0x3B] = k["owner"], k["size"], k["known"], k["walls"], k["building"] & 255
        struct.pack_into("<I", rec, 0x56, 901 + i if k["live"] else 0)
        o.cpu.mem_write(CITIES + 92 * i, bytes(rec))
    for i, u in enumerate(c["units"]):
        rec = bytearray(40)
        struct.pack_into("<hhhH", rec, 0, *u["at"], 0, u["flags"])
        rec[8], rec[9], rec[0x0A], rec[0x0B], rec[0x0C], rec[0x0D] = u["type"], u["owner"], u["spent"], u["seen"], u["damage"], 0xFF
        rec[0x11], rec[0x12] = u["orders"], u["home"]
        struct.pack_into("<hh", rec, 0x14, *u["word"])
        struct.pack_into("<hh", rec, 0x1A, -1, -1)
        struct.pack_into("<I", rec, 0x1E, 100 + i if u["live"] else 0)
        o.cpu.mem_write(UNITS + 40 * i, bytes(rec))
    for i in range(28):
        o.w(0x607736 + 2 * i, c["wonders"][i], "<h")
        o.w(0x5F5C18 + i, c["expiry"][i], "<b")


def set_frame(o, c):
    o.cpu.mem_write(FRAME - 0x970, b"\x5A" * 0x970)
    f = c["frame"]
    o.w(FRAME - SETTLERS, f["settlers"], "<i")
    o.w(FRAME - LAND_CITIES, f["land_cities"], "<i")
    for off, counts in ((FOUNDERS, f["founders"]), (SITES, f["sites"])):
        o.cpu.mem_write(FRAME - off, bytes(1024))
        for land, n in counts.items():
            o.w(FRAME - off + 4 * land, n, "<i")


def j(values, sep="+"):
    return sep.join(map(str, values)) or "-"


def encode(c, moves):
    f = c["frame"]
    counts = collections.defaultdict(list)
    for (name, k, i), value in sorted(c["tables"].items()):
        counts[(name, k)].append((i, value))
    tables = []
    for (name, k), pairs in counts.items():
        # Runs of one value: `first-last=value`.
        out = []
        for i, v in pairs:
            if out and out[-1][1] == i - 1 and out[-1][2] == v:
                out[-1][1] = i
            else:
                out.append([i, i, v])
        tables.append(f"{name}:{k}:" + ",".join(f"{a}={v}" if a == b else f"{a}-{b}={v}" for a, b, v in out))
    return " ".join((
        c["part"],
        j((c["civ"], c["human"], c["active"], c["game"], c["options"], c["scenario"], c["turn"], c["difficulty"], c["strongest"],
           c["leader"], c["expansion"], c["all_units"]), ","),
        "".join(f"{b0:02x}{b1:02x}{land:02x}{owner:x}" for b0, b1, land, owner in (c["tiles"][t] for t in tiles_on_map())),
        j(j(t, ",") for t in c["types"]),
        j(j((u["type"], u["owner"], *u["at"], int(u["live"]), u["flags"], u["seen"], u["damage"], u["orders"], u["home"], *u["word"], m), ",")
          for u, m in zip(c["units"], moves)),
        j(j((*k["at"], k["owner"], k["size"], int(k["live"]), k["flags"], k["known"], k["walls"], k["building"]), ",") for k in c["cities"]),
        j((f"{v:x}" for v in c["treaty"]), ","), j(c["attitude"], ","), j(c["government"], ","),
        j((f"{k}:{i}={v}" for k, row in enumerate(c["techs"]) for i, v in enumerate(row) if v), ","),
        j(c["wonders"], ","), j(c["expiry"], ","),
        j(j((i, *n), ",") for i, n in sorted(c["notes"].items())), j(j((l, *r), ",") for l, r in sorted(c["records"].items())),
        j(tables),
        f"{f['settlers']};{f['land_cities']};{j((f'{l}={n}' for l, n in f['founders'].items()), ',')};"
        f"{j((f'{l}={n}' for l, n in f['sites'].items()), ',')}"))


def run_case(o, c):
    setup(o, c)
    moves = [o.call(MOVES_LEFT, i) if u["live"] else 0 for i, u in enumerate(c["units"])]
    set_frame(o, c)
    before, frame = o.image(), o.frame()
    o.run_range(*PARTS[c["part"]], c["civ"])
    diff = {a: v for a, v in changed(before, o.image(), IMAGE).items() if a not in SCRATCH}
    after = o.frame()
    for base, old in frame.items():
        diff.update(changed(old, after[base], base))
    return f"{encode(c, moves)} -> {runs(diff)} {j(o.asks)}"


def run_round(o, rng):
    o.reset()
    human = rng.choice((0, 1, 2, 0xFE, 0xFF, rng.randrange(256), rng.randrange(256)))
    top = rng.choice((2, 8, 256))
    counts = [[rng.randrange(top) for _ in range(4)] for _ in range(8)]
    o.w(0x60765B, human, "<B")
    for k in range(8):
        o.cpu.mem_write(CIV + STRIDE * k + 0x1F, bytes(counts[k]))
    o.cpu.mem_write(0x6287E8, bytes(rng.randrange(256) for _ in range(8)))
    before = o.image()
    o.call(ROUND)
    diff = changed(before, o.image(), IMAGE)
    assert all(0x6287E8 <= a < 0x6287F0 for a in diff), "an unexpected write"
    now = bytes(o.cpu.mem_read(0x6287E8, 8)).hex()
    return f"round {human} {''.join(f'{v:02x}' for row in counts for v in row)} -> {now[:8]} {now[8:]}"


def branches(o, binary):
    """The conditional branches of the ranges with a side no context took."""
    import capstone
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    total, missing = 0, []
    for low, high in ((0x5063C6, 0x50840F), (ROUND, 0x473BBE)):
        for i in md.disasm(o.pristine[low - IMAGE:high - IMAGE], low):
            if i.mnemonic.startswith("j") and i.mnemonic != "jmp":
                total += 1
                for side, at in (("taken", int(i.op_str, 16)), ("not taken", i.address + i.size)):
                    if at < high and not o.edges[(i.address + i.size, at)]:
                        missing.append(f"{i.address:x} {side}")
    return {"conditional_branches": total, "sides_not_reached": missing}


HEADER = """\
# part civ,human,active,game_flags,options,scenario_flags,turn,difficulty,strongest,leader,expansion,all_units
#  tiles(terrain,bits,landmass,owner; 12x12, stored order) types(domain,attack,defence,hits,role,advanced,moves)
#  units(type,owner,x,y,live,flags,seen,damage,orders,home,word14,word16,moves_left) cities(x,y,owner,size,live,flags,known,improvements1,building)
#  treaties attitudes(the civ's own rows; another row k holds 0x2000 and 100 where k + j is odd, else 8 and 0) governments techs(civ:byte=value) wonders expiry notes(slot,x,y,map,kind,value) landmass_records(land,+0,+2)
#  tables(name:civ:first-last=value or entry=value) frame(settlers;land_cities;founders;sites) -> changed bytes(address:bytes; the frame is at 0x10e000) production asks(land:city)
# round human counts(4 bytes a civ) -> fewest most
"""


def main():
    here = Path(__file__).resolve().parent.parent
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--count", type=int, default=1000, help="contexts of each part (the whole range takes the same)")
    p.add_argument("--seed", type=int, default=117)
    p.add_argument("--out", default=str(here / "docs/evidence/strategy-tables.json"))
    p.add_argument("--vectors", default=str(here / "docs/evidence/strategy-tables-vectors.txt"))
    args = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    o.census()
    lines = []
    # The parts are interleaved, each with its own generator, so that any prefix holds all of them.
    rngs = {part: random.Random(f"{args.seed}:{part}") for part in (*PARTS, "round")}
    for _ in range(args.count):
        for part in PARTS:
            lines.append(run_case(o, random_case(rngs[part], part)))
        lines.append(run_round(o, rngs["round"]))
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "probe": "tools/strategy_tables_check.py",
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "edition": "ToT 1.1 (civ2.bak, unpatched)",
        "routines": {name: f"{a:#x}..{b:#x}" for name, (a, b) in PARTS.items()} | {"round": "0x473ac9"},
        "replaced_callees": {"0x434d81": "the production chooser, recorded, answers 0"},
        "contexts_per_part": args.count,
        "seed": args.seed,
        "branches": branches(o, binary),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text(text)
    print(json.dumps(report["branches"]), report["vectors_sha256"][:16], len(text))


if __name__ == "__main__":
    main()
