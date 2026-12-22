#!/usr/bin/env python3
"""The unit AI's rest block, the Partisan rest gate: `0x50ee31` from `0x511bc6` to the join
`0x511e58` (#114).

The probe class of part B again: the unit AI is entered at `0x511bc6` from a sentinel frame with
the locals this gate reads (the unit's type `-0x104`, the unit `-0x168`, the owner `-0x180`, the
busy-city flag `-0x158`, the fortress mark `-0xb8`, the nearest city `-0x84`, the own nearest
city `-0x3c`, the tile `-0xd0`/`-0xe4`, the landmass `-0xfc`), and stops at the join `0x511e58`
(every path of this block reaches it; the claim block after the join is a later slice).

What it does: a Partisan (type 9) with the record byte `+0xa` clear maintains the record's wait
counter `+0xf` (`0x607c67`) — busy decrements it when nonzero, unbusy increments it below 15 —
and once the counter reaches 10 clears the fortress mark `-0xb8`. While the mark stands, it
scans every live city of the active map on the unit's landmass except the nearest city
(`-0x84`): the smallest diamond distance `0x566dad` to the unit's tile wins (9999 init; on a
tie the unit's own civ's city wins), tracked in `-0x34`/`-0x160`. At the tail, when the own
nearest city `-0x3c` is not the nearest city: a found city of ANOTHER civ — or no city at all —
clears `-0xb8` (the Partisan stops resting); a found own city keeps it. The frame carries the
final mark, the loop's `-0x34`/`-0x160`/`-0x134` and the counter byte's final value. The block's
callees (the landmass `0x5701d1`, the distance `0x566dad`) run native; nothing is stubbed.

Known context: the type-flag test at the paradrop block's head (`0x5115e7`) routes every
non-paratrooper here; this gate decides whether a Partisan may keep resting on its fortress.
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

ENTRY = 0x511BC6
JOIN = 0x511E58
CITIES = 0x5FD150
COUNT = 0x607668
MAP = 0x6762F8


class Original(ub.Original):
    ENTRY = ENTRY
    STUB_GOTO = False
    STOPS = {
        JOIN: "511e58",
        0x512067: "512067",  # must not be reached; the join stop fires first
    }


def random_case(rng, slots):
    case = ua.random_case(rng)
    mover = case["units"][0]
    mover["owner"] = rng.randrange(1, 8)
    case["slot0"] = 0
    case["type_seed"] = rng.choice((9, 9, 9, 9, 0, 5, 22))
    case["rec_a"] = rng.choice((0, 0, 0, 0, 1, 2))
    case["busy_city"] = rng.choice((0, 0, 0, 1))
    case["fort"] = rng.choice((1, 1, 1, 0))
    case["near_slot"] = rng.choice((-1, -1, 1, 2, 3))
    if case["near_slot"] > len(case["cities"]):
        case["near_slot"] = len(case["cities"]) or -1
    case["own_near"] = rng.choice((-1, -1, 1, 2, 3))
    if case["own_near"] > len(case["cities"]):
        case["own_near"] = len(case["cities"]) or -1
    case["counter"] = rng.choice((0, 0, 1, 5, 9, 10, 11, 14, 15))
    case["city_count"] = max(1, au.CITY_SLOT + len(case["cities"]) - rng.choice((0, 0, 0, 1, 2)))
    # The tile's landmass local: the harness's map holds one land landmass (1)
    # and ocean (2), so 2 exercises the landmass refusal of every city.
    case["landmass"] = rng.choice((1, 1, 1, 1, 2))
    low.low_unit(slots, case, [mover], 0.25)
    return case


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0A, case["rec_a"], "<B")
    o.w(base + 0x0F, case["counter"], "<B")
    o.w(COUNT, case["city_count"], "<h")
    before = o.r(base + 0x0F, "<B")
    count = o.r(COUNT, "<h")
    locals_ = {0x104: case["type_seed"], 0x168: mover["slot"], 0x180: me,
               0x158: case["busy_city"], 0xB8: case["fort"], 0x84: case["near_slot"],
               0x3C: case["own_near"], 0xD0: mover["at"][0], 0xE4: mover["at"][1],
               0xFC: case["landmass"]}
    stop = o.run_part(locals_)
    after = o.r(base + 0x0F, "<B")
    # Every city slot the loop walks, as the harness holds it: dead slots read
    # as zeroed records (the effective record, not the case's list).
    cities = []
    for c in range(max(0, count)):
        rec = CITIES + 92 * c
        cities.append(f"{o.r(rec, '<h')},{o.r(rec + 2, '<h')},"
                      f"{o.r(rec + 0xA, '<B')},{int(o.r(rec + 0x56, '<i') != 0)}")
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') & 15:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}" for t in sea.tiles_on_map())
    frame = ua.j(f"{off:x}={v:x}" for off, v in sorted(o.writes.items()))
    line = " ".join(map(str, [
        f"{case['type_seed']},{case['rec_a']},{case['busy_city']},{case['fort']},"
        f"{case['near_slot']},{case['own_near']},{before},{count},{case['landmass']},{me}",
        ",".join(map(str, [mover["slot"], mover["type"], me,
                           mover["at"][0], mover["at"][1]])),
        "+".join(cities) if cities else "-",
        tiles, "->", stop, frame, after]))
    return line, (stop, after)


def main():
    here = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser()
    ap.add_argument("--count", type=int, default=2000)
    ap.add_argument("--seed", type=int, default=5825)
    ap.add_argument("--out", default=str(here / "docs/evidence/ai-rest-partisan.json"))
    ap.add_argument("--vectors", default=str(here / "docs/evidence/ai-rest-partisan-vectors.txt"))
    args = ap.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    slots = random.Random(f"slot0:{args.seed}")  # its own stream: the cases stay as they were
    slot0: dict[str, int] = {}
    stops: dict[str, int] = {}
    lines = []
    for k in range(args.count):
        case = random_case(rng, slots)
        low.tally(slot0, case)
        line, (stop, _after) = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_rest_partisan_check.py",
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
