#!/usr/bin/env python3
"""The unit AI's war-target city picker: `0x50ee31` from `0x51469d` to
`0x514a0f` (#114).

The probe class of part B: the unit AI is entered at `0x51469d` from a sentinel
frame with the locals this block reads (the unit `-0x168`, the role mask `-8`,
the owner `-0x180`, the own-city distance `-0x38`, the own city `-0x3c`, the
unit landmass `-0xfc` and the unit's tile `-0xd0`/`-0xe4`), stopping only at
`0x514a0f` (both the early gates and the end of the city loop). Nothing is
stubbed: `0x57054f`, `0x5701d1`, `0x435ca5`, `0x4358f8`, `0x566dad` and
`0x505b1f` run natively.

What it does: running go-to orders (`0x0c`) or a mask without bits 0/1 leaves
at `0x514a0f`. The city table (`0x607668` slots) is walked: live cities of the
active map of ANOTHER owner whose treaty word `me -> owner` has bit `0x2000`
(war), whose tile holds no unit (`0x57054f < 0`), which share water with the
own city at own distance 0 (`0x435ca5`) or touch the unit's water body
otherwise (`0x4358f8`), get the diamond distance (`0x566dad`) as their score.
The score halves when some human civ (`0x60765b` bit) is allied to me
(`me -> ally` bit 8) and at war with the city's owner (`ally -> owner` bit
`0x2000`), and doubles when the city's flag byte `+9` has bit `0x08`. Each new
lowest score sets the unit byte `+0xf` to `city & 7` and issues
`0x505b1f(unit, 0x49, x, y)` (orders `0x0c`, destination and mission `0x49`).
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

ENTRY = 0x51469D
STOPS = {0x514A0F: "514a0f"}
GOTO = 0x505B1F
CITY_COUNT = 0x607668
HUMANS = ua.HUMANS
TREATY = ap.TREATY
STRIDE = 3348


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


def add_unit(case, typ, owner, at):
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
    n = rng.choice((1, 2, 3, 4, 5))
    spots = rng.sample(tiles, n)
    others = [c for c in range(1, 8) if c != me]
    case["cities"] = [
        {"at": t, "owner": rng.choice(others), "airport": False, "lifted": False,
         "flags": rng.choice((0, 0, 0, 0x08000000, 0x08000000))}
        for t in spots
    ]
    case["units"] = [mover]
    case["placement"] = [mover["slot"]]
    tids = sorted(au.UNIT_TYPES)
    for _ in range(rng.choice((0, 1, 2))):
        c = rng.choice(case["cities"])
        add_unit(case, rng.choice(tids), rng.randrange(0, 8), c["at"])
    mover["type"] = rng.choice(tids)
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
    case["humans"] = rng.choice((0, 0xFE, 0xAA, 0x54, 0x80, 0x02, rng.randrange(256)))
    words = {}
    for a in range(8):
        for b in range(8):
            words[(a, b)] = rng.choice((0, 0x2000, 0x2000, 0x8, 0x2008, 0x0C,
                                        0x200C, 0x20, 0x10, 0x2001))
    for c in case["cities"]:
        words[(me, c["owner"])] = rng.choice((0x2000, 0x2000, 0x2000, 0x2008, 0x0, 0x20))
        for ally in range(1, 8):
            if ally != c["owner"]:
                words[(ally, c["owner"])] = rng.choice((0x2000, 0x2000, 0x2000, 0, 0x8))
        if rng.random() < 0.6:
            words[(me, rng.choice([a for a in range(1, 8) if a != me]))] |= 0x8
    case["words"] = words
    case["mask"] = rng.choice((1, 2, 3, 0x83, 0, 0x80))
    case["own_distance"] = rng.choice((0, 0, 0, 1, 2, 5))
    case["own_slot"] = rng.choice(list(range(1, n + 1)))
    case["landmass"] = rng.choice((1, 2, 2, 3, 4, 5))
    case["city_count"] = rng.choice((4, 8, 16, 20))
    case["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0xC, 3, 1))
    case["mission"] = rng.choice((0, 0x41, 0x49, 0x62))
    case["work"] = rng.choice((0, 1, 7, 8, 0xFF))
    case["goto"] = rng.choice(((-1, -1), (0, 0), (3, 4), tuple(spots[0])))
    mover["orders"] = case["orders"]
    if rng.random() < 0.5:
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
    for i, c in enumerate(case["cities"]):
        o.w(sea.CITIES + 92 * (1 + i) + 6, c["flags"], "<I")
    o.w(CITY_COUNT, case["city_count"], "<h")
    o.w(HUMANS, case["humans"], "<B")
    for (a, b), word in case["words"].items():
        o.w(TREATY + a * STRIDE + 4 * b, word, "<I")
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0F, case["work"], "<B")
    o.w(base + 0x11, case["orders"], "<B")
    o.w(base + 0x0E, case["mission"], "<B")
    o.w(base + 0x14, case["goto"][0], "<h")
    o.w(base + 0x16, case["goto"][1], "<h")
    locals_ = {
        0x168: mover["slot"], 0x8: case["mask"], 0x180: me,
        0x38: case["own_distance"], 0x3C: case["own_slot"], 0xFC: case["landmass"],
        0xD0: mover["at"][0], 0xE4: mover["at"][1],
    }
    stop = o.run_part(locals_)
    cities = ua.j(f"{c['at'][0]},{c['at'][1]},{c['owner']},0x{c['flags']:x}"
                  for c in case["cities"])
    unit = (f"{mover['slot']},{mover['type']},{me},{mover['at'][0]},{mover['at'][1]},"
            f"0x{case['work']:x},0x{case['orders']:x},0x{case['mission']:x},"
            f"{case['goto'][0]},{case['goto'][1]}")
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 3, '<B'):x}"
        for t in sea.tiles_on_map())
    words = ",".join(f"{case['words'].get((a, b), 0):x}" for a in range(8) for b in range(8))
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    after = (f"0x{o.r(base + 0x0F, '<B'):x},0x{o.r(base + 0x11, '<B'):x},"
             f"0x{o.r(base + 0x0E, '<B'):x},"
             f"{o.r(base + 0x14, '<h')},{o.r(base + 0x16, '<h')}")
    calls = "+".join(o.goto_calls) if o.goto_calls else "-"
    line = " ".join(map(str, [
        f"{case['mask']},{case['own_distance']},{case['own_slot']},"
        f"{case['landmass']},{case['city_count']},{case['humans']}",
        cities, unit, tiles, words, "->", stop, frame, after, calls]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5895)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-war-city.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-war-city-vectors.txt"))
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
        "probe": "tools/ai_ferry_war_city_check.py",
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
