#!/usr/bin/env python3
"""Original turn-start unit upkeep: healing and helicopter attrition (#564).

Executes the unpatched civ2.bak per-civ unit pass 0x471cdf(civ) under
Unicorn on synthetic contexts (the harness of tools/sea_transport_check.py
and tools/unit_loss_check.py). 0x4725c8, a civ's turn start, calls it just
before the civ's city pass 0x4709d1. For every live unit of the civ the pass
clears flag bits 0x40 (the unit tried to move this turn: the move routine
0x54c69b sets it for every direction but Skip Turn) and 0x10, then:

* a unit that moved, of a range-0 air type (a helicopter) without @UNITS_
  ADVANCED flag 0x04, outside a city tile (improvements & 0x82 == 0x02),
  loses a tenth of its hit points (damage clamped to hit points - 1);
* a damaged unit that did not move heals; the amount depends on the
  nearest city of its civ (0x42ffcc: the last city slot at the least
  0x566dad distance, then 0x566c40 distance), a fortress, Barracks, an
  Airport or a Port Facility there, and airbases;
* a unit healed to full under orders 3 (sentry) wakes up, except a land
  unit on an ocean tile (aboard a ship).

The contexts put units of civs 1 and 2 of every domain on land and ocean,
moved or not, damaged or not, under several orders, near or on cities of
both civs with any of those buildings, on fortresses, airbases (various
tile owners) and roads. Replaced callees: the tile redraw 0x467d19 (UI)
and, for completeness, the progress display 0x468ade, which the pass
reaches only when 0x607652 is 3 or more (0 here). The probe types are
synthetic; the vectors hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sea_transport_check as sea  # noqa: E402
import unit_loss_check as ul  # noqa: E402

UNITS, TYPES = sea.UNITS, sea.TYPES
W = H = 20
OCEAN = 10
SLOTS = 16
CITY_SLOTS = 8
UPKEEP = 0x471CDF
PROGRESS = 0x468ADE
BARRACKS, AIRPORT, PORT = 2, 32, 34
# Probe unit types: id -> (domain, range, hit points, @UNITS_ADVANCED flags).
UNIT_TYPES = {
    20: (0, 0, 1, 0),
    22: (0, 0, 2, 0),
    24: (0, 0, 3, 4),
    30: (2, 0, 2, 0),
    31: (2, 0, 4, 0),
    40: (1, 1, 2, 0),  # Fighter-like
    41: (1, 2, 2, 0),  # Bomber-like
    42: (1, 0, 2, 0),  # Helicopter-like
    43: (1, 0, 3, 0),
    46: (1, 0, 2, 4),  # helicopter that keeps its hit points
}
ORDERS = (0xFF, 0xFF, 3, 3, 2, 1, 4)
IMPROVEMENTS = (0, 0, 0x40, 0x42, 0x10)
OWNERS = (15, 15, 0, 1, 2)


class Original(ul.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._progress, begin=PROGRESS, end=PROGRESS)

    def _progress(self, cpu, _address, _size, _):
        self.popups.append("PROGRESS")
        self._return(cpu, 0, 8)


def land_tiles(terrain):
    return [t for t, v in terrain.items() if v != OCEAN]


def near(rng, at, spread):
    while True:
        x = at[0] + rng.randrange(-spread, spread + 1)
        y = at[1] + rng.randrange(-spread // 2, spread // 2 + 1)
        if (x + y) % 2 == 0 and 0 <= x < W and 0 <= y < H:
            return (x, y)


def random_case(rng):
    # Random terrain for drawing positions; only the tiles that end up
    # holding a city or a unit keep it, every other tile is ocean.
    terrain = {t: (rng.randrange(10) if rng.random() < 0.6 else OCEAN) for t in sea.tiles_on_map()}
    land = land_tiles(terrain)
    cities = []
    for _ in range(rng.choice((0, 1, 2, 2, 3, 4))):
        at = rng.choice(land)
        if any(c["at"] == at for c in cities):
            continue
        buildings = [b for b in (BARRACKS, AIRPORT, PORT) if rng.random() < 0.4]
        cities.append({"slot": rng.randrange(CITY_SLOTS), "at": at, "owner": rng.choice((1, 1, 2)),
                       "buildings": buildings})
    seen = set()
    cities = [c for c in cities if not (c["slot"] in seen or seen.add(c["slot"]))]
    tiles = {}
    units = []
    for slot in rng.sample(range(SLOTS), rng.randrange(4, 13)):
        typ = rng.choice(list(UNIT_TYPES))
        if cities and rng.random() < 0.7:
            c = rng.choice(cities)
            at = c["at"] if rng.random() < 0.35 else near(rng, c["at"], rng.choice((1, 2, 3, 4, 6)))
        else:
            at = near(rng, (10, 10), 9)
        hp = 10 * UNIT_TYPES[typ][2]
        flags = (0x40 if rng.random() < 0.5 else 0) | (0x10 if rng.random() < 0.3 else 0)
        flags |= 0x2000 if rng.random() < 0.2 else 0
        damage = 0 if rng.random() < 0.25 else rng.randrange(1, hp)
        units.append({"slot": slot, "type": typ, "owner": rng.choice((1, 1, 1, 2)), "at": at,
                      "flags": flags, "damage": damage, "orders": rng.choice(ORDERS)})
        if at not in tiles:
            tiles[at] = (rng.choice(IMPROVEMENTS), rng.choice(OWNERS))
    city_tiles = {c["at"] for c in cities}
    # A city tile holds a city (bit 0x02) and perhaps a road, nothing else.
    tiles = {at: ((imp & 0x10) | 0x02 if at in city_tiles else imp, owner)
             for at, (imp, owner) in tiles.items()}
    for at in city_tiles:
        tiles.setdefault(at, (0x02, 15))
    terrain = {t: terrain[t] if t in tiles else OCEAN for t in terrain}
    return {"civ": rng.choice((1, 1, 1, 2)), "terrain": terrain, "cities": cities,
            "tiles": tiles, "units": units}


def setup(o, case):
    o.reset()
    o.w(sea.GAME_FLAGS, 0x10, "<H")
    o.w(sea.MAP_W, W, "<h")
    o.w(sea.MAP_H, H, "<h")
    o.w(sea.MAP_AREA, (W // 2) * H, "<h")
    o.w(sea.CUR_MAP, 0, "<i")
    o.w(sea.TILES, sea.TILE_BASE, "<I")
    o.w(0x607652, 0, "<B")
    tiles = bytearray((W // 2) * H * 6)
    for t in sea.tiles_on_map():
        off = sea.stored(*t) * 6
        tiles[off] = case["terrain"][t]
        tiles[off + 3] = 1 if case["terrain"][t] != OCEAN else 2
        tiles[off + 4] = 0xFF
        tiles[off + 5] = 0xF0
    for at, (imp, owner) in case["tiles"].items():
        tiles[sea.stored(*at) * 6 + 1] = imp
        tiles[sea.stored(*at) * 6 + 5] = owner << 4
    o.cpu.mem_write(sea.TILE_BASE, bytes(tiles))
    o.cpu.mem_write(sea.CITIES, bytes(92 * CITY_SLOTS))
    o.w(sea.CITY_COUNT, CITY_SLOTS, "<h")
    for c in case["cities"]:
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, *c["at"], 0)
        rec[0x0A], rec[0x0B] = c["owner"], 3
        for b in c["buildings"]:
            rec[0x36 + (b >> 3)] |= 1 << (b & 7)
        struct.pack_into("<I", rec, 0x56, 901 + c["slot"])
        o.cpu.mem_write(sea.CITIES + 92 * c["slot"], bytes(rec))
    for typ, (domain, rng_range, hp, advanced) in UNIT_TYPES.items():
        rec = bytearray(40)
        rec[9], rec[10], rec[0x0B], rec[0x0E] = domain, 3, rng_range, 10 * hp
        rec[0x24] = advanced
        o.cpu.mem_write(TYPES + 40 * typ, bytes(rec))
    o.cpu.mem_write(UNITS, bytes(40 * SLOTS))
    o.w(0x607660, SLOTS, "<h")
    o.w(0x607666, SLOTS, "<h")
    o.w(0x67A6E0, 1, "<i")
    o.w(sea.HUMAN_MASK, 2, "<B")
    for u in case["units"]:
        rec = bytearray(40)
        struct.pack_into("<hhh", rec, 0, *u["at"], 0)
        struct.pack_into("<H", rec, 6, u["flags"])
        rec[8], rec[9], rec[0x0B], rec[0x0C] = u["type"], u["owner"], 0xFF, u["damage"]
        rec[0x0D], rec[0x11], rec[0x12] = 0xFF, u["orders"], 0xFF
        struct.pack_into("<hh", rec, 0x14, -1, -1)
        struct.pack_into("<hh", rec, 0x1A, -1, -1)
        struct.pack_into("<I", rec, 0x1E, 100 + u["slot"])
        o.cpu.mem_write(UNITS + 40 * u["slot"], bytes(rec))


def run_case(o, case):
    setup(o, case)
    o.call(UPKEEP, case["civ"])
    after = []
    for u in case["units"]:
        base = UNITS + 40 * u["slot"]
        after.append((u["slot"], o.r(base + 6, "<H"), o.r(base + 0x0C, "<B"), o.r(base + 0x11, "<B")))
    return encode(case, after, o.popups)


def joined(values):
    return "+".join(map(str, values)) or "-"


def encode(case, after, popups):
    cities = joined(f"{c['slot']},{c['at'][0]},{c['at'][1]},{c['owner']},"
                    + (".".join(map(str, c["buildings"])) or "none") for c in case["cities"])
    tiles = joined(f"{x},{y},{'0123456789o'[case['terrain'][(x, y)]]},{imp},{owner}"
                   for (x, y), (imp, owner) in sorted(case["tiles"].items()))
    units = joined(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},{u['flags']},"
                   f"{u['damage']},{u['orders']}" for u in case["units"])
    return " ".join([str(case["civ"]), cities, tiles, units, "->",
                     joined(",".join(map(str, a)) for a in after), joined(popups)])


HEADER = (
    "# civ cities(slot,x,y,owner,buildings) "
    "tiles(x,y,terrain('o' ocean),improvements,owner nibble; every other tile is ocean, unimproved, "
    "owner 15) units(slot,type,owner,x,y,flags,damage,orders) "
    "-> after(slot,flags,damage,orders) popups\n"
    "# map 20x20, game flags 0x10; landmass byte 1 on land, 2 on ocean. types: "
    + " ".join(f"{t}:domain{d},range{r},h{h},advanced{a:#x}"
               for t, (d, r, h, a) in UNIT_TYPES.items()) + "\n")


def run(binary, count, seed=5641):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=1000, help="contexts")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    changed = healed = worn = woke = 0
    for line in lines:
        f = line.split()
        before = {int(u.split(",")[0]): u.split(",") for u in f[3].split("+")}
        for a in f[5].split("+"):
            slot, flags, damage, orders = map(int, a.split(","))
            b = before[slot]
            changed += damage != int(b[6])
            healed += damage < int(b[6])
            worn += damage > int(b[6])
            woke += orders != int(b[7])
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x471cdf(civ), called by the civ turn start 0x4725c8 before 0x4709d1",
        "replacement_callees": {
            "0x467d19": "tile redraw (UI)",
            "0x468ade": "progress display (UI), unreached: 0x607652 is 0",
            "as tools/unit_loss_check.py": "the rest of that harness's replacements, unreached",
        },
        "cases": len(lines),
        "units_healed": healed,
        "units_worn": worn,
        "units_woken": woke,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"cases": report["cases"], "healed": healed, "worn": worn, "woken": woke,
                      "vectors_sha256": report["vectors_sha256"]}))


if __name__ == "__main__":
    main()
