#!/usr/bin/env python3
"""The unit AI's role-7 land logic, the caravan destination choice: `0x50ee31` from
`0x51073e` (the role == 7 branch, land tile) to the tails `0x51b22e`..`0x51b23d` (#114).

The probe class of part B again: the unit AI is entered at `0x51073e` from a sentinel frame
with the locals this block reads (the effective role `-0xe0` (7), the unit `-0x168`, the owner
`-0x180`, the tile `-0xd0`/`-0xe4`, the landmass `-0xfc`, the own nearest city `-0x3c`, the
nearest city `-0x84` and its landmass `-0x100`), and stops at the tails `0x51b22e` (the go-to
issued), `0x51b233` (the disband), `0x51b23d` (go-to orders stand). The disband `0x56c652` is
stubbed and reported; `0x505b1f` runs natively and writes the unit's go-to orders. A write hook
on the frame lists every local written. The vectors hold synthetic maps and numbers only.

What it does: the caravan's home city is the record byte `+0x12` (255 none → the own nearest
city `-0x3c`; still none → the disband). Every live city on the active map sharing the unit's
tile's landmass is scored: was the city in the home city's established trade routes
(`route_count` `+0x3c`, the partner slots `+0x46` — a match clears `-0xc0`); the distance to the
home city (`0x566dad`) times the two cities' cached trade (`+0x20`) over 24; an own city halves,
a foreign city adds `(200 − attitude) × d / 100` (the attitude `0x4546ae` clamped by `0x566a30`);
a city NOT in the home routes halves; the score multiplies by `(5 − route_count[i]) / 5`; the
near-city penalty (the nearest city on the unit's landmass, foreign and human: ÷3, ÷2 again);
the best city wins and takes `0x505b1f(unit, 0x63, x, y)` — the establish-trade-route mission.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_gate_check as low  # noqa: E402
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ENTRY = 0x51073E
DISBAND = 0x56C652
CITIES, CITY_COUNT = 0x5FD150, 0x607668
ROUTE_COUNT, ROUTE_PARTNERS = 0x3C, 0x46


class Original(ub.Original):
    ENTRY = ENTRY
    STOPS = {
        0x51B229: "51b229",
        0x51B22E: "51b22e",
        0x51B233: "51b233",
        0x51B23D: "51b23d",
        0x51B0BB: "51b0bb",
        0x51ADD9: "51add9",
        0x510EE4: "510ee4",
    }
    STUB_GOTO = False

    def __init__(self, binary):
        super().__init__(binary)
        self.disband = False
        self.cpu.hook_add(UC_HOOK_CODE, self._disband, begin=DISBAND, end=DISBAND)

    def _disband(self, cpu, _address, _size, _):
        self.disband = True
        self._return(cpu, 0)

    def run_part(self, locals_):
        self.disband = False
        return super().run_part(locals_)


def random_case(rng, slots):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    mover["type"] = rng.choice(au.LAND)
    case["slot0"] = 0
    case["orders"] = rng.choice((0xFF, 0xFF, 0xC))
    # The go-to destination: a city's tile half of the time, else any tile.
    if case["cities"] and rng.random() < 0.5:
        case["goto"] = rng.choice(case["cities"])["at"]
    else:
        case["goto"] = (rng.randrange(2, 18), rng.randrange(2, 18))
    # The home city: a city's slot, or 255 (none → the own nearest city).
    if case["cities"] and rng.random() < 0.7:
        case["home"] = 1 + rng.randrange(len(case["cities"]))
    else:
        case["home"] = 255
    # The home city's established trade routes: the destination city slots.
    case["routes"] = sorted(rng.sample(
        range(1, max(2, len(case["cities"]) + 1)), rng.randrange(0, min(3, len(case["cities"])) + 1)))
    # The near-city penalty's inputs: the nearest city and its landmass.
    case["near_city"] = rng.choice((0, 0, 1)) if not case["cities"] else \
        rng.choice((-1, 0, 0, 1 + rng.randrange(len(case["cities"]))))
    case["near_lm"] = 1
    for c in case["cities"]:
        c["flags6"] = rng.choice((0, 0, 8, 8))
    case["city_count"] = max(1, au.CITY_SLOT + len(case["cities"]) - rng.choice((0, 0, 0, 1)))
    case["attitudes"] = [rng.choice((0, 10, 50, 90, 100)) for _ in range(8)]
    case["trade"] = [rng.randrange(0, 30) for _ in range(8)]
    case["humans"] = rng.choice((0, 0xFF, rng.randrange(256)))
    low.low_unit(slots, case, [mover], 0.25)
    return case


def joined(values):
    return "+".join(map(str, values)) or "-"


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    o.w(au.UNITS + 40 * mover["slot"] + 9, me, "<B")
    o.w(au.UNITS + 40 * mover["slot"] + 0x11, case["orders"], "<B")
    o.w(au.UNITS + 40 * mover["slot"] + 0x12, case["home"], "<B")
    o.w(au.UNITS + 40 * mover["slot"] + 0x14, case["goto"][0], "<h")
    o.w(au.UNITS + 40 * mover["slot"] + 0x16, case["goto"][1], "<h")
    # The home city's trade routes: the count `+0x3c` and the partner slots
    # `+0x46` (words). The home slot is the city-table slot (1-based here).
    home = case["home"]
    if home != 255:
        rec = sea.CITIES + 92 * home
        o.w(rec + ROUTE_COUNT, len(case["routes"]), "<B")
        for j, dest in enumerate(case["routes"]):
            o.w(rec + ROUTE_PARTNERS + 2 * j, dest, "<h")
    # Every city's route count and cached trade (the +0x20 word).
    for k in range(len(case["cities"])):
        rec = sea.CITIES + 92 * (au.CITY_SLOT + k)
        o.w(rec + ROUTE_COUNT, len(case["routes"]) if au.CITY_SLOT + k == home else 0, "<B")
        o.w(rec + 0x20, case["trade"][au.CITY_SLOT + k] if au.CITY_SLOT + k < 8 else 0, "<h")
    o.w(sea.CITY_COUNT, case["city_count"], "<h")
    for civ in range(8):
        o.w(0x5F68E8 + 3348 * me + civ, case["attitudes"][civ], "<B")
    o.w(ua.HUMANS, case["humans"], "<B")
    base = au.UNITS + 40 * mover["slot"]
    before = (o.r(base + 0x11, "<B"), o.r(base + 0xE, "<B"), o.r(base + 0x14, "<h"),
              o.r(base + 0x16, "<h"))
    own = case["near_city"]
    nearest = own if own else (1 if case["cities"] else -1)
    locals_ = {0xE0: 7, 0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0],
               0xE4: mover["at"][1], 0xFC: 1, 0x3C: own, 0x84: nearest, 0x100: 1}
    stop = o.run_part(locals_)
    after = (o.r(base + 0x11, "<B"), o.r(base + 0xE, "<B"), o.r(base + 0x14, "<h"),
             o.r(base + 0x16, "<h"))
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())
    return encode(case, stop, o, before, after, tiles), (stop, after, o.disband)


def encode(case, stop, o, before, after, tiles):
    mover = case["units"][0]
    j = ua.j
    cities = j(f"{c['at'][0]},{c['at'][1]},{c['owner']},{c.get('flags6', 0)}" for c in case["cities"])
    frame = j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    return " ".join(map(str, [
        f"{case['city_count']},{case['humans']}",
        f"{mover['slot']},{mover['type']},{mover['owner']},{mover['at'][0]},{mover['at'][1]},"
        f"{before[0]:#x},{before[2]},{before[3]},{case['orders']:#x},{case['home']},"
        f"{','.join(map(str, case['routes'])) or 255},{case['near_city']}",
        f"{case['trade'][0]},{case['trade'][1]},{case['trade'][2]},{case['trade'][3]},"
        f"{case['trade'][4]},{case['trade'][5]},{case['trade'][6]},{case['trade'][7]}",
        f"{case['attitudes'][0]},{case['attitudes'][1]},{case['attitudes'][2]},"
        f"{case['attitudes'][3]},{case['attitudes'][4]},{case['attitudes'][5]},"
        f"{case['attitudes'][6]},{case['attitudes'][7]}",
        cities, tiles, "->", stop, frame, ",".join(map(str, after)), int(o.disband)]))


HEADER = (
    "# unit AI role 7 land, 0x51073e -> tails: globals(city_count, humans) unit"
    "(slot,type,owner,x,y, orders+0x11,goto_x+0x14,goto_y+0x16, orders arg, home +0x12, "
    "home routes(count + partner slots), near city) trade(+0x20 per city slot 0..7) "
    "attitudes(me row 0..7) cities(x,y,owner,flags+6) tiles(before) -> stop frame_writes "
    "unit_after(+0x11,+0xe,+0x14,+0x16) disband\n")


def run(binary, count, seed=5785, tally=None):
    o = Original(binary)
    rng = random.Random(seed)
    slots = random.Random(f"slot0:{seed}")  # its own stream: the cases stay as they were
    results = []
    for _ in range(count):
        case = random_case(rng, slots)
        if tally is not None:
            low.tally(tally, case)
        results.append(run_case(o, case))
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=2000)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    slot0 = {}
    results = run(binary, args.cases, tally=slot0)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    stops = {}
    disbanded = 0
    for _, (stop, _, disband) in results:
        stops[stop] = stops.get(stop, 0) + 1
        disbanded += int(disband)
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x50ee31 (unit AI) from 0x51073e to the 0x51b2xx tails",
              "cases": len(results), "stops": dict(sorted(stops.items())),
              "disbanded": disbanded,
              "slot0": dict(sorted(slot0.items())), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
