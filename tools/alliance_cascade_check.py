#!/usr/bin/env python3
"""Original alliance cascade 0x454cc7(who, whom) (#566), the whole routine, which clears the
alliance between two civs (0x454500) and runs the unit expulsion 0x454917 twice, as (who, whom)
and (whom, who): every unit of the first civ that stands nearer to a city of the other than to
any city of its own (a ship by the water it floats on, a land unit by the landmass the other civ
holds a city on) is moved to its own nearest city. Executed from the unpatched civ2.bak under
Unicorn on the 20x20 wrapping map of tools/air_units_check.py with real tiles (terrain,
landmass bytes), cities and units.

Run unchanged: the whole routine, the treaty clear 0x454500, the nearest-city search
0x42fffc/0x435dd0 (with the civ filter), the tile accessors 0x5701d1 (landmass) and 0x57012c
(ocean), the distance 0x566dad and the water test 0x4358f8. Replaced callees (recorded as calls,
declared in the report): the unit detach 0x56c174 (`detach:unit`) and the placement 0x569f41
(`place:unit:x:y:map:flag`, the unit's position is written); the redraw 0x467e21, the message
boxes and the text helpers (the screen civ is the barbarians, so no box is shown). The vectors
hold synthetic maps and numbers only.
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
import airlift_paradrop_check as ap  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ROUTINE = 0x454CC7
DETACH, PLACE = 0x56C174, 0x569F41
CITY_LANDMASSES = 0x5F6E70
MODE, CURSOR_Y, CURSOR_X = 0x67A6E8, 0x5F46FC, 0x5F46F8
ROLE = 0x12  # the unit type record's role byte (0x5f4712 - 0x5f4700)
LANDMASS_IDS = (1, 2, 3, 5)
CENTER = (10, 10)


class Original(ap.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address, hook in ((DETACH, self._detach), (PLACE, self._place),
                              (0x467E21, self._redraw)):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)

    def _redraw(self, cpu, _address, _size, _):
        self._return(cpu, 0)

    def _detach(self, cpu, _address, _size, _):
        self.popups.append(f"detach:{self._arg(cpu, 1)}")
        self._return(cpu, 0)

    def _place(self, cpu, _address, _size, _):
        unit, x, y, mapid, flag = (self._arg(cpu, n) for n in range(1, 6))
        self.popups.append(f"place:{unit}:{x}:{y}:{mapid}:{flag}")
        base = au.UNITS + 40 * unit
        self.w(base, x, "<h")
        self.w(base + 2, y, "<h")
        self._return(cpu, 0)


def random_case(rng):
    a, b, c = rng.sample((1, 2, 3), 3)
    terrain = {t: au.OCEAN for t in sea.tiles_on_map()}
    land = []
    for t in sea.window(CENTER):
        if rng.random() < 0.55:
            terrain[t] = rng.randrange(10)
            land.append(t)
    landmass = {}
    for t in sea.tiles_on_map():
        # Two land masses (west and east of the centre) and two bodies of water (north, south).
        if terrain[t] == au.OCEAN:
            landmass[t] = 2 if t[1] < CENTER[1] else 5
        else:
            landmass[t] = 1 if t[0] < CENTER[0] else 3
    window = sea.window(CENTER)
    spots = list(window)
    rng.shuffle(spots)
    cities = []
    for _ in range(rng.randrange(2, 7)):
        pool = [t for t in spots if terrain[t] != au.OCEAN] or spots
        at = pool[0]
        spots.remove(at)
        cities.append({"at": at, "owner": rng.choice((a, a, b, b, c)), "airport": False,
                       "lifted": False})
    units = []
    free = list(range(au.SLOTS))
    rng.shuffle(free)
    for _ in range(rng.randrange(2, 9)):
        slot = free.pop()
        at = rng.choice(window)
        units.append({"slot": slot, "type": rng.choice(sorted(au.UNIT_TYPES)),
                      "owner": rng.choice((a, a, a, b, c)), "at": at, "orders": rng.choice((0xFF, 0xFF, 3, 0x0B)),
                      "spent": 0, "counter": 0, "damage": 0, "veteran": 0})
    roles = {t: 0 for t in au.UNIT_TYPES}
    for t in rng.sample(sorted(au.UNIT_TYPES), 3):
        roles[t] = 7
    return {"kind": "fly", "variant": "x", "terrain": terrain, "landmass": landmass,
            "units": units, "placement": [u["slot"] for u in units], "cities": cities,
            "a": a, "b": b, "roles": roles,
            "words": [rng.choice((0x8, 0x9, 0xD, 0x2008, 0x1, 0x8, 0)) for _ in range(2)],
            "city_landmasses": [rng.choice((0, 0, 1, 3)) for _ in LANDMASS_IDS],
            "mode": rng.choice((0, 1, 1)), "active": rng.choice([u["slot"] for u in units]),
            "origin_flags": 0, "seed": rng.randrange(1 << 31), "difficulty": 2, "humans": 2,
            "net": 0, "range": 4, "treaties": {}, "verdict": 0, "answer": 0, "pick": -1,
            "target": units[0]["at"], "flag10": 0}


def setup(o, case):
    au.CITY_SLOT = 1
    ap.setup(o, case)
    tiles = sea.TILE_BASE
    for t, mass in case["landmass"].items():
        o.w(tiles + sea.stored(*t) * 6 + 3, mass, "<B")
    for typ, role in case["roles"].items():
        o.w(au.TYPES + 40 * typ + ROLE, role, "<B")
    o.cpu.mem_write(CITY_LANDMASSES + 3348 * case["b"], bytes(256))
    for mass, count in zip(LANDMASS_IDS, case["city_landmasses"]):
        o.w(CITY_LANDMASSES + 3348 * case["b"] + mass, count, "<B")
    o.w(MODE, case["mode"], "<i")
    o.w(sea.ACTIVE, case["active"], "<h")
    o.w(CURSOR_Y, 7777, "<h")
    o.w(CURSOR_X, 8888, "<h")
    o.w(0x67A6E0, 0, "<i")  # the screen civ: the barbarians, so the alliance box is not shown
    o.w(ap.TREATY + 3348 * case["a"] + 4 * case["b"], case["words"][0], "<I")
    o.w(ap.TREATY + 3348 * case["b"] + 4 * case["a"], case["words"][1], "<I")


def run_case(o, case):
    setup(o, case)
    o.call(ROUTINE, case["a"], case["b"])
    units = {u["slot"]: ap.unit_state(o, u["slot"]) for u in case["units"]}
    return encode(case, {"calls": o.popups, "units": units,
                         "cursor": (o.r(CURSOR_Y, "<h"), o.r(CURSOR_X, "<h")),
                         "words": (o.r(ap.TREATY + 3348 * case["a"] + 4 * case["b"], "<I"),
                                   o.r(ap.TREATY + 3348 * case["b"] + 4 * case["a"], "<I"))})


def joined(values):
    return "+".join(map(str, values)) or "-"


def encode(case, out):
    window = sea.window(CENTER)
    cells = "".join("o" if case["terrain"][t] == au.OCEAN else str(case["terrain"][t])
                    for t in window)
    masses = "".join(str(case["landmass"][t]) for t in window)
    cities = joined(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"])
    units = joined(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},{u['orders']}"
                   for u in case["units"])
    roles = ",".join(str(t) for t, r in sorted(case["roles"].items()) if r == 7)
    state = joined(",".join(map(str, out["units"][u["slot"]])) for u in case["units"])
    return " ".join(map(str, [
        case["a"], case["b"], cells, masses, cities, units, roles,
        ",".join(map(str, case["city_landmasses"])), f"{case['mode']},{case['active']}",
        f"{case['words'][0]:x},{case['words'][1]:x}", "->",
        joined(out["calls"]), f"{out['cursor'][0]},{out['cursor'][1]}",
        f"{out['words'][0]:x},{out['words'][1]:x}", state]))


HEADER = (
    "# a b window_terrain(9x9 diamond window around 10,10 row-major, o = ocean) window_landmass "
    "cities(x,y,owner) units(slot,type,owner,x,y,orders) role7_types city_landmasses(b: landmass "
    "1,2,3,5) mode,active_slot words(a>b,b>a hex, before) -> calls(detach:unit, place:unit:x:y:map:flag) "
    "cursor(y,x) words(after) unit_after(alive,x,y,orders,spent,damage,counter,flags)\n"
    "# map 20x20 wrapping, landmass 1 west and 3 east land, 2 north and 5 south water; a is the "
    "civ whose units move, b the civ whose cities they stand by\n")


def run(binary, count, seed=454917):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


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
    moved = sum("place:" in line.split(" -> ")[1] for line in lines)
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x454cc7 (alliance cascade: the alliance cleared, units expelled via 0x454917)", "cases": a.count,
              "moving_cases": moved, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
