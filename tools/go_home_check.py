#!/usr/bin/env python3
"""Original "go home": the unit's nearest refuge and an aircraft's fuel budget (#564, #562).

Executes the unpatched civ2.bak routine 0x4a3a6f(unit) under Unicorn, on the
harness of tools/air_units_check.py (same tile and unit records, terrain,
type table, movement allowance 0x568da2). The human Set Home City command
0x54884e calls it when the unit is not in a city (the AI calls it from ten
places, 0x50bb58..0x50fc2a); it never looks at the unit's home city. It
chooses a refuge and either gives the unit a Go To order there or ends its
movement:

* the nearest city of the unit's civ, by the wrapped distance 0x566c40, ties
  to the lowest city slot; a land unit (type domain 0) only considers cities
  on its own landmass (tile byte +3, 0x5701d1), any other unit any city;
* an air unit (domain 1) also considers the nearest of its civ's units that
  carries air units (type flag 0x80, or, for a missile (flag 0x1000), a
  Submarine (flag 0x08)), anywhere on the map and itself included, and the
  nearest airbase among the 45 tiles of the table 0x5d1620/0x5d1650 around it
  (not ocean, with an owner (0x5704a5), not occupied by another civ (0x57054f));
* the refuge is the city, then the airbase if strictly nearer, then the
  carrier if strictly nearer still. An air unit that already stands on an
  owned airbase does nothing, or, for a civ that is not human (0x60765b),
  ends its movement (Skip Turn 0x56cddc);
* for a human civ's unit of range 1 or more, the refuge must be within
  ((range - (turns aloft + 1)) * allowance (0x568da2) + moves left (0x568f99))
  / 3 tiles of it, or nothing happens (the figure the unit panel shows as
  fuel);
* a refuge on the unit's own tile ends its movement; otherwise the unit gets
  orders 0x0c (Go To) with the refuge at record +0x14/+0x16 and no step is
  taken here.

Contexts: any probe unit type of civ 1 or 2 (land, ship, Fighter, Bomber,
Helicopter, Stealth, missile, a range-4 type) anywhere on a 20x20 map, wrapping
or flat, with cities, airbases (occupied or not, any owner), other units
(carriers, submarines, air units) and several landmasses; the human mask is
0, 2, 4 or 6. The vectors hold synthetic maps and numbers only.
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
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_loss_check as ul  # noqa: E402

GO_HOME = 0x4A3A6F
W = H = sea.W
OCEAN = 10
LOCAL, ENEMY = 1, 2
SLOTS = 16
CITY_SLOTS = 8
MIXED = tuple(au.UNIT_TYPES)
CARRIERS = (31, 32, 31, 32, 40, 41, 44)


SKIP_TURN = 0x56CDDC


class Original(au.Original):
    """The harness plus a counter on Skip Turn 0x56cddc (which the routine
    runs unchanged): a unit whose allowance is already spent shows no other
    sign of it."""

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.skips = 0
        self.cpu.hook_add(UC_HOOK_CODE, self._skip, begin=SKIP_TURN, end=SKIP_TURN)

    def _skip(self, _cpu, _address, _size, _):
        self.skips += 1


def land(x, y):
    return (x + y) % 2 == 0


def on_map():
    return [(x, y) for y in range(H) for x in range(y % 2, W, 2)]


def pick_near(rng, centre, close=0.5):
    """A tile, within 6 of `centre` half the time."""
    tiles = on_map()
    if rng.random() < close:
        near = [t for t in tiles if abs(t[0] - centre[0]) <= 6 and abs(t[1] - centre[1]) <= 6]
        return rng.choice(near)
    return rng.choice(tiles)


def random_case(rng):
    mover_type = rng.choice(au.AIR if rng.random() < 0.5 else MIXED)
    city_rate = rng.choice((0.55, 0.55, 0.12))
    domain, moves, rng_range = au.UNIT_TYPES[mover_type][:3]
    where = rng.choice(on_map())
    # The map: land blobs around three centres, two ocean bodies.
    centres = [rng.choice(on_map()) for _ in range(3)]
    density = rng.choice((0.35, 0.5, 0.65))
    tiles = {}
    for t in on_map():
        if rng.random() < density:
            nearest = min(range(3), key=lambda i: (abs(t[0] - centres[i][0]) + abs(t[1] - centres[i][1]), i))
            tiles[t] = {"ocean": False, "landmass": 1 + nearest}
        else:
            tiles[t] = {"ocean": True, "landmass": 10 + (t[1] * 2 // H)}
    for t in tiles.values():
        t["improvements"], t["owner"] = 0, 15
    cities = []
    for slot in range(CITY_SLOTS):
        if rng.random() < city_rate:
            at = pick_near(rng, where)
            owner = rng.choice((LOCAL, LOCAL, ENEMY))
            cities.append({"slot": slot, "at": at, "owner": owner, "alive": 1})
            tiles[at]["improvements"] |= 0x02
            tiles[at]["owner"] = owner
        elif rng.random() < 0.2:
            cities.append({"slot": slot, "at": where, "owner": LOCAL, "alive": 0})
    for _ in range(rng.choice((0, 1, 2, 4, 6, 8))):
        at = pick_near(rng, where, 0.7)
        if tiles[at]["improvements"] & 0x02:
            continue
        tiles[at]["improvements"] |= rng.choice((0x42, 0x42, 0x42, 0x40, 0x10))
        tiles[at]["owner"] = rng.choice((15, LOCAL, LOCAL, ENEMY))
        if rng.random() < 0.4:
            tiles[at]["improvements"] |= 0x01
    units = []
    full = 3 * moves
    spent = rng.choice((0, 0, rng.randrange(full + 1), rng.randrange(full + 1), full - 1))
    counter = rng.randrange(rng_range + 2) if rng_range else 0
    units.append({"slot": 0, "type": mover_type, "owner": rng.choice((LOCAL, LOCAL, LOCAL, ENEMY)),
                  "at": where, "spent": spent, "damage": rng.choice((0, 0, rng.randrange(10))),
                  "counter": counter})
    for slot in range(1, SLOTS):
        if rng.random() < 0.4:
            typ = rng.choice(CARRIERS if rng.random() < 0.5 else MIXED)
            units.append({"slot": slot, "type": typ, "owner": rng.choice((LOCAL, LOCAL, ENEMY)),
                          "at": pick_near(rng, where), "spent": 0, "damage": 0, "counter": 0})
    if rng.random() < 0.4:  # the mover's own tile: a city or an airbase of any owner
        tiles[where]["improvements"] |= rng.choice((0x42, 0x42, 0x40))
        tiles[where]["owner"] = rng.choice((15, LOCAL, ENEMY))
    return {"tiles": tiles, "cities": cities, "units": units,
            "humans": rng.choice((2, 2, 2, 0, 6, 4)), "flat": rng.random() < 0.2}


def setup(o, case):
    o.reset()
    o.w(0x5F5EB8, 3, "<B")
    o.w(ul.TRIREME_CHANCE, 2, "<B")
    o.cpu.mem_write(ul.WONDER_CITY, b"\xff\xff" * 28)
    o.w(ul.EVENTS_ON, 1, "<i")
    o.w(sea.GAME_FLAGS, 0x10 | (0x8000 if case["flat"] else 0), "<H")
    o.w(0x607658, 0, "<B")
    o.w(sea.MAP_W, W, "<h")
    o.w(sea.MAP_H, H, "<h")
    o.w(sea.MAP_AREA, (W // 2) * H, "<h")
    o.w(sea.CUR_MAP, 0, "<i")
    o.w(sea.TILES, sea.TILE_BASE, "<I")
    o.w(sea.TURN, 37, "<h")
    for terrain, cost in enumerate(sea.MOVE_COST):
        o.w(sea.TERRAIN + 24 * terrain, cost, "<B")
        o.w(sea.TERRAIN + 24 * terrain + 1, ul.DEFENSE[terrain], "<B")
    for civ in range(8):
        o.w(0x5DEAD0 + 4 * civ, sea.HEAP + 0x400 * civ, "<I")
    tiles = bytearray((W // 2) * H * 6)
    for (x, y), t in case["tiles"].items():
        off = sea.stored(x, y) * 6
        tiles[off] = OCEAN if t["ocean"] else 2
        tiles[off + 1] = t["improvements"]
        tiles[off + 3] = t["landmass"]
        tiles[off + 4] = 0xFF
        tiles[off + 5] = (t["owner"] << 4) | 0x0
    o.cpu.mem_write(sea.TILE_BASE, bytes(tiles))
    o.cpu.mem_write(sea.CITIES, bytes(92 * CITY_SLOTS))
    o.w(sea.CITY_COUNT, CITY_SLOTS, "<h")
    for c in case["cities"]:
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, *c["at"], 0)
        rec[0x0A], rec[0x0B] = c["owner"], 3
        if c["alive"]:
            struct.pack_into("<I", rec, 0x56, 901 + c["slot"])
        o.cpu.mem_write(sea.CITIES + 92 * c["slot"], bytes(rec))
    for typ, (domain, moves, rng_range, attack, defense, hp, fp, hold, flags) in au.UNIT_TYPES.items():
        rec = bytearray(40)
        struct.pack_into("<I", rec, 4, flags)
        rec[9], rec[10], rec[0x0B] = domain, 3 * moves, rng_range
        rec[0x0C], rec[0x0D], rec[0x0E], rec[0x0F] = attack, defense, 10 * hp, fp
        rec[0x11] = hold
        o.cpu.mem_write(sea.TYPES + 40 * typ, bytes(rec))
    o.cpu.mem_write(sea.UNITS, bytes(40 * SLOTS))
    o.w(0x607660, SLOTS, "<h")
    o.w(0x607666, SLOTS, "<h")
    o.w(0x67A6E0, LOCAL, "<i")
    o.w(0x607655, LOCAL, "<B")
    o.w(sea.HUMAN_MASK, case["humans"], "<B")
    o.w(0x607657, 0, "<B")
    for u in case["units"]:
        rec = bytearray(40)
        struct.pack_into("<hhh", rec, 0, *u["at"], 0)
        rec[8], rec[9], rec[0x0D], rec[0x12] = u["type"], u["owner"], 0xFF, 0xFF
        rec[0x0A], rec[0x0C], rec[0x0F] = u["spent"], u["damage"], u["counter"] & 0xFF
        rec[0x11] = 0xFF
        struct.pack_into("<hh", rec, 0x14, -1, -1)
        struct.pack_into("<I", rec, 0x1E, 100 + u["slot"])
        o.cpu.mem_write(sea.UNITS + 40 * u["slot"], bytes(rec))
    o.w(sea.ACTIVE, 0, "<h")


def run_case(o, case):
    setup(o, case)
    o.skips = 0
    o.call(GO_HOME, 0)
    base = sea.UNITS
    return (o.r(base + 0x11, "<B"), o.r(base + 0x14, "<h"), o.r(base + 0x16, "<h"), o.skips)


def encode(case, after):
    land_row = "".join(
        chr(ord("a") + t["landmass"] - 10) if t["ocean"] else str(t["landmass"] - 1)
        for _, t in sorted(case["tiles"].items(), key=lambda kv: (kv[0][1], kv[0][0])))
    special = "+".join(f"{x},{y},{t['improvements']},{t['owner']}"
                       for (x, y), t in sorted(case["tiles"].items())
                       if t["improvements"] or t["owner"] != 15) or "-"
    cities = "+".join(f"{c['slot']},{c['at'][0]},{c['at'][1]},{c['owner']},{c['alive']}"
                      for c in case["cities"]) or "-"
    units = "+".join(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},"
                     f"{u['spent']},{u['damage']},{u['counter']}" for u in case["units"])
    orders, gx, gy, skips = after
    return " ".join(map(str, (f"{case['humans']},{int(case['flat'])}", land_row, special, cities,
                              units, orders, gx, gy, skips)))


HEADER = (
    "# humans,flat(1 = no wrap) land(the 200 on-map tiles row-major: 0-2 land of that landmass, "
    "a/b ocean of that body) tiles(x,y,improvements,owner nibble: only tiles with either set) "
    "cities(slot,x,y,owner,alive) units(slot,type,owner,x,y,spent,damage,turns_aloft; "
    "the first is the unit sent home) -> orders goto_x goto_y skip_turns\n"
    "# orders 255 and goto -1,-1: no order; orders 12: Go To; skip_turns 1: Skip Turn 0x56cddc ran "
    "(the unit's movement ended)\n"
    "# types (domain,moves,range,flags): "
    + " ".join(f"{t}:{d},{m},{r},{fl:#x}" for t, (d, m, r, _a, _d, _h, _f, _hold, fl) in au.UNIT_TYPES.items())
    + "\n# the movement-unit divisor byte 0x5f5eb8 is 3; game flags 0x10, plus 0x8000 on a flat map\n")


def run(binary, count, seed=5647):
    o = Original(binary)
    rng = random.Random(seed)
    lines = []
    for _ in range(count):
        case = random_case(rng)
        lines.append(encode(case, run_case(o, case)))
    return lines


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=1000)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    orders = [line.split()[5] for line in lines]
    skips = [line.split()[8] for line in lines]
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x4a3a6f (go home)",
        "replacement_callees": {"none": "the routine and its helpers run unchanged; the harness's "
                                        "replacements of tools/air_units_check.py stay in place"},
        "cases": len(lines),
        "go_to": orders.count("12"),
        "skipped": skips.count("1"),
        "no_order": orders.count("255") - skips.count("1"),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "go_to", "skipped", "no_order", "vectors_sha256")}))


if __name__ == "__main__":
    main()
