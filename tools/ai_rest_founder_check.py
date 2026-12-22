#!/usr/bin/env python3
"""The unit AI's rest block, the role-5 city-founder branch: `0x50ee31` from `0x511491` to the
exits `0x51b210`/`0x5115e7` (#114).

The probe class of part B again: the unit AI is entered at `0x511491` from a sentinel frame with
the locals this branch reads (the role-5 flag `-0x150`, the nearest city `-0x84`, its distance
`-0x178`, the busy-city flag `-0x158`), and stops at the founding exit `0x51b210` or the
fall-through `0x5115e7` (the shared path's continuation). The founding `0x4a3201` is stubbed and
reported.

What it does: a role-5 unit whose nearest city is HUMAN-owned (the `1 << owner` bit of
`0x60765b`), on difficulty `0x607658` > 0, with the busy-city flag clear and the city more than
one tile away, whose owner's rates byte `0x5f68b8 + 3348*owner` exceeds the unit's own civ's,
standing on ground worth at least 9 (`0x570390`, zeroed by a polluted flag byte
`0x570f15 & 0x82 == 0x80`) and far enough (`14 - distance <= value`), founds a city
(`0x4a3201(unit, -1, 0)` — reported, tail `51b210`); everything else falls through.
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
import ai_rest_check as ar  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_b_check as ub  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402
from unicorn import UC_HOOK_CODE  # noqa: E402

ENTRY = 0x511491
FOUND = 0x4A3201
RATES = 0x5F68B8
DIFFICULTY = 0x607658
HUMANS = 0x60765B


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = {
        0x51B210: "51b210",
        0x5115E7: "5115e7",
    }

    def __init__(self, binary):
        super().__init__(binary)
        self.founded = False
        self.cpu.hook_add(UC_HOOK_CODE, self._found, begin=FOUND, end=FOUND)

    def _found(self, cpu, _address, _size, _):
        self.founded = True
        self._return(cpu, 1)

    def run_part(self, locals_):
        self.founded = False
        return super().run_part(locals_)


def random_case(rng, slots):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    case["slot0"] = 0
    case["role5"] = rng.choice((1, 1, 1, 0))
    case["difficulty"] = rng.choice((0, 5, 5, 5))
    case["near_slot"] = rng.choice((-1, -1, 1, 2, 3))
    if case["near_slot"] > 0:
        case["near_slot"] = min(case["near_slot"], max(1, len(case["cities"])))
    case["near_dist"] = rng.choice((0, 1, 2, 4, 6, 8, 12))
    case["busy_city"] = rng.choice((0, 0, 0, 1))
    case["humans"] = rng.choice((0, 0xFF, rng.randrange(256)))
    case["rates"] = [rng.choice((0, 0, 4, 8)) for _ in range(8)]
    case["fert"] = rng.choice((0, 0, 3, 9, 9, 12, 15))
    case["pollute"] = rng.choice((0, 0, 0, 0x80))
    low.low_unit(slots, case, [mover], 0.25)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, me, "<B")
    o.w(DIFFICULTY, case["difficulty"], "<B")
    o.w(HUMANS, case["humans"], "<B")
    for civ in range(8):
        o.w(RATES + 3348 * civ, case["rates"][civ], "<B")
    tbase = sea.TILE_BASE + sea.stored(*mover["at"]) * 6
    o.w(tbase + 1, case["pollute"], "<B")
    o.w(tbase + 5, (o.r(tbase + 5, "<B") & 0xF0) | case["fert"], "<B")
    before = o.r(base + 0x11, "<B")
    locals_ = {0x150: case["role5"], 0x84: case["near_slot"],
               0x178: case["near_dist"], 0x158: case["busy_city"],
               0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0],
               0xE4: mover["at"][1], 0xFC: 1}
    stop = o.run_part(locals_)
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') & 15:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    # The effective owner: the city record the harness actually holds (an
    # unwritten slot reads as zeros, owner 0).
    nearest_owner = -1
    if case["near_slot"] > 0:
        nearest_owner = o.r(sea.CITIES + 92 * case["near_slot"] + 0xA, "<B")
    line = " ".join(map(str, [
        f"{case['role5']},{case['difficulty']},{case['near_slot']},{nearest_owner},"
        f"{case['near_dist']},{case['busy_city']},{case['humans']}",
        ",".join(map(str, case["rates"])),
        f"{mover['slot']},{mover['type']},{me},{mover['at'][0]},{mover['at'][1]},{before}",
        tiles, "->", stop, frame, int(o.founded)]))
    return line, (stop, o.founded)


HEADER = (
    "# unit AI rest role-5 city founder, 0x511491 -> exits: flags(role5, difficulty,"
    " nearest slot, nearest owner, nearest dist, busy city, humans) rates(0x5f68b8 per civ 0..7)"
    " unit(slot,type,owner,x,y,orders+0x11) tiles(improvements,owner,fertility) -> stop"
    " frame_writes founded\n")


def run(binary, count, seed=5815, tally=None):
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
    founded = 0
    for _, (stop, f) in results:
        stops[stop] = stops.get(stop, 0) + 1
        founded += int(f)
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x50ee31 (unit AI) from 0x511491 to the 0x5115e7 exits",
              "cases": len(results), "stops": dict(sorted(stops.items())),
              "founded": founded,
              "slot0": dict(sorted(slot0.items())), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
