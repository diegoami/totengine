#!/usr/bin/env python3
"""The unit AI's ferry city picker: `0x50ee31` from `0x514344` to `0x51469d`
(#114).

The probe class of part B: the unit AI is entered at `0x514344` from a sentinel
frame with the locals this block reads (the hold flag `-0x1c`, the effective
role `-0xe0`, the busy flag `-0x158`, the unit `-0x168`, the role mask `-8`,
the owner `-0x180`, the own-city distance `-0x38`, the own city `-0x3c` and
the unit landmass `-0xfc`), stopping at `0x51b1c0`, `0x515af3` or `0x51469d`.
Nothing is stubbed: the city/water/distance/owner accessors, `0x505b1f` and the
AI-slot lookup `0x479509` run natively over the vector's map, cities, units,
counters table (`0x5f7270`) and 48-entry AI slot table (`0x5f73b2` + 8k).

What it does: a nonzero hold flag leaves at `0x51b1c0`; a non-role-4 unit with
the busy flag leaves at `0x515af3`. A running go-to (orders `0x0c`), a mask
without bits 0 or 1, or a zero type hold byte leaves at `0x51469d`. Otherwise
the city table (`0x607668` slots) is walked: live cities of the active map of
the owner with counter `0x5f7270[me][landmass] == 1`, sharing water with the
own city at own distance 0 (`0x435ca5`) or touching the unit's water body
otherwise (`0x4358f8`), are scored by the diamond distance `0x566dad`; when
the tile holds a unit (`0x57054f >= 0`) the score loses its third when the AI
slot lookup `0x479509(me, x, y, map, 1)` is nonzero. Each new lowest score
gives the unit `0x505b1f(unit, 0x41, x, y)` (go-to orders, destination and
mission byte `0x41`).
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
import ai_ring_gate_check as low  # noqa: E402
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402

ENTRY = 0x514344
STRIDE = 3348
LANDMASSES = 6
COUNTERS = 0x5F7270
AI_SLOTS = 0x5F73B2
CITY_COUNT = 0x607668
STOPS = {
    0x51B1C0: "51b1c0",
    0x515AF3: "515af3",
    0x51469D: "51469d",
}
GOTO = 0x505B1F


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.goto_calls = []
        self.cpu.hook_add(UC_HOOK_CODE, self._goto, begin=GOTO, end=GOTO)

    def _goto(self, cpu, _address, _size, _):
        values = [self._arg(cpu, n) for n in range(1, 5)]
        self.goto_calls.append(":".join(map(str, values)))

    def run_part(self, locals_):
        self.goto_calls = []
        return super().run_part(locals_)


def add_unit(case, typ, owner, at, rng):
    if len(case["units"]) >= 14:
        return
    slot = next(s for s in range(2, au.SLOTS) if s not in {u["slot"] for u in case["units"]})
    case["units"].append({"type": typ, "owner": owner, "at": at, "orders": 0xFF,
                          "spent": 0, "counter": 0, "damage": 0, "veteran": 0, "slot": slot})
    case["placement"].append(slot)


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    me = mover["owner"]
    case["slot0"] = 0
    origin = mover["at"]
    tiles = list(sea.tiles_on_map())
    n = rng.choice((1, 2, 2, 3, 4))
    spots = rng.sample(tiles, n)
    case["cities"] = [
        {"at": t, "owner": me if rng.random() < 0.7 else rng.randrange(1, 8),
         "airport": False, "lifted": False}
        for t in spots
    ]
    case["units"] = [mover]
    case["placement"] = [mover["slot"]]
    tids = sorted(au.UNIT_TYPES)
    # Some city tiles get a unit (the tile unit flag/owner drives 0x57054f).
    for _ in range(rng.choice((0, 1, 2, 3))):
        c = rng.choice(case["cities"])
        add_unit(case, rng.choice(tids), rng.randrange(0, 8), c["at"], rng)
    mover["type"] = rng.choice(tids)
    case["types"] = {typ: rng.choice((0, 0, 1, 2, 3, 5, 8)) for typ in tids}
    # Terrain and landmass of every tile.
    case["terrain"] = {}
    case["landmass_map"] = {}
    for t in tiles:
        case["terrain"][t] = rng.choice((0, 2, 2, 2, 10))
        case["landmass_map"][t] = rng.choice((1, 2, 2, 3, 4, 5))
    for c in case["cities"]:
        if rng.random() < 0.7:
            around = [t for t in ap.near(rng, c["at"], 1) if t != c["at"]]
            if around:
                case["terrain"][rng.choice(around)] = au.OCEAN
    case["counters"] = [rng.choice((0, 1, 1, 1, 2, 3, 4)) for _ in range(8 * LANDMASSES)]
    case["slots"] = []
    for _ in range(48):
        case["slots"].append((
            rng.choice([c["at"][0] for c in case["cities"]] + [0, 1, 2, 5, rng.randrange(20)]),
            rng.choice([c["at"][1] for c in case["cities"]] + [0, 1, 2, 5, rng.randrange(20)]),
            rng.choice((0, 0, 0, 1)),
            rng.choice((1, 1, 1, 0, 2)),
            rng.choice((-16, -5, -1, 0, 0, 1, 2, 4, 8, 32, 127, -128)),
        ))
    case["hold_flag"] = rng.choice((0, 0, 0, 1))
    case["role"] = rng.choice((4, 4, 4, 1, 0, 2, 5))
    case["busy"] = rng.choice((0, 0, 0, 1))
    case["mask"] = rng.choice((0, 1, 2, 3, 0x83, 0x80, 0x21, 0x40))
    case["own_distance"] = rng.choice((0, 0, 0, 1, 2, 5))
    case["own_slot"] = rng.choice(list(range(1, n + 1)))
    case["landmass"] = rng.choice((1, 2, 2, 3, 4, 5))
    case["city_count"] = rng.choice((4, 8, 16, 20))
    case["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0xC, 3, 1))
    case["mission"] = rng.choice((0, 0x41, 0x62, 0x75))
    case["goto"] = rng.choice(((-1, -1), (0, 0), (3, 4), tuple(spots[0])))
    mover["orders"] = case["orders"]
    # Target the passing gates often.
    if rng.random() < 0.5:
        case["hold_flag"] = 0
        case["role"] = 4
        case["mask"] = rng.choice((1, 2, 3, 0x83))
        case["orders"] = rng.choice((0xFF, 0xFF, 3, 1))
        mover["orders"] = case["orders"]
    low.low_unit(rng, case, case["units"], 0.4)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for t in sea.tiles_on_map():
        off = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(off, case["terrain"][t], "<B")
        o.w(off + 3, case["landmass_map"][t], "<B")
    for typ, hold in case["types"].items():
        o.w(au.TYPES + 40 * typ + 0x11, hold, "<b")
    for i, c in enumerate(case["cities"]):
        rec = sea.CITIES + 92 * (1 + i)
        o.w(rec + 6, 0, "<I")
    o.w(CITY_COUNT, case["city_count"], "<h")
    for civ in range(8):
        for lm in range(LANDMASSES):
            o.w(COUNTERS + civ * STRIDE + lm, case["counters"][civ * LANDMASSES + lm], "<B")
    base = au.UNITS + 40 * mover["slot"]
    for k, (x, y, m, kind, value) in enumerate(case["slots"]):
        at = AI_SLOTS + me * STRIDE + 8 * k
        o.w(at, x, "<h")
        o.w(at + 2, y, "<h")
        o.w(at + 4, m, "<h")
        o.w(at + 6, kind, "<b")
        o.w(at + 7, value, "<b")
    o.w(base + 0x11, case["orders"], "<B")
    o.w(base + 0x0E, case["mission"], "<B")
    o.w(base + 0x14, case["goto"][0], "<h")
    o.w(base + 0x16, case["goto"][1], "<h")
    locals_ = {
        0x1C: case["hold_flag"], 0xE0: case["role"], 0x158: case["busy"],
        0x168: mover["slot"], 0x8: case["mask"], 0x180: me,
        0x38: case["own_distance"], 0x3C: case["own_slot"], 0xFC: case["landmass"],
        0xD0: mover["at"][0], 0xE4: mover["at"][1],
    }
    stop = o.run_part(locals_)
    types = ua.j(f"{typ},{hold}" for typ, hold in sorted(case["types"].items()))
    cities = ua.j(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"])
    unit = (f"{mover['slot']},{mover['type']},{me},{mover['at'][0]},{mover['at'][1]},"
            f"0x{case['orders']:x},0x{case['mission']:x},"
            f"{case['goto'][0]},{case['goto'][1]}")
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 3, '<B'):x}"
        for t in sea.tiles_on_map())
    counters = ",".join(str(v) for v in case["counters"])
    slots = "+".join("".join(f"{v & 0xFFFF:04x}" for v in e) for e in case["slots"])
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    after = (f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x},"
             f"{o.r(base + 0x14, '<h')},{o.r(base + 0x16, '<h')}")
    calls = "+".join(o.goto_calls) if o.goto_calls else "-"
    line = " ".join(map(str, [
        f"{case['hold_flag']},{case['role']},{case['busy']},{case['mask']},"
        f"{case['own_distance']},{case['own_slot']},{case['landmass']},"
        f"{case['city_count']}",
        cities, types, unit, tiles, counters, slots, "->", stop, frame, after, calls]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5885)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-city.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-city-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    slot0: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        low.tally(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_ferry_city_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "count": args.count,
        "seed": args.seed,
        "slot0": dict(sorted(slot0.items())),
        "vectors_sha256": hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text("\n".join(lines) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "vectors_sha256"}))
    print("sha256", report["vectors_sha256"][:16], "…")


if __name__ == "__main__":
    main()
