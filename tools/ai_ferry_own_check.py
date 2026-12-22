#!/usr/bin/env python3
"""The unit AI's own-city picker: `0x50ee31` from `0x51544e` to `0x5156f5` (#114).

Entered at `0x51544e` (after the trade-city picker, `tools/ai_ferry_own_check.py`) from a sentinel frame
with the unit `-0x168`, the role mask `-8`, the civ `-0x180`, the own-city distance `-0x38` and slot
`-0x3c`, the water body `-0xfc` and the unit's tile `-0xd0`/`-0xe4`; stops at `0x5156f5` (the go-to skip
and the end of the city loop). Nothing is stubbed.

What it does: go-to orders (`0x0c`) skip the block. Live cities of the active map that belong to the
unit's civ, are at least 8 steps away (`0x566dad`), are not on the unit's landmass (`0x5701fc`), whose
landmass counter `0x5f7270[me][landmass]` is not 4, and that the unit can reach (`0x435ca5` from the own
city at own distance 0, `0x4358f8` with the water body otherwise) are scored by that distance, doubled
when the mask has not the counter's bit; the strictly lowest (below 999) issues
`0x505b1f(unit, 0x35, x, y)`.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_common as rc  # noqa: E402
import ai_ring_gate_check as low  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x51544E
STOPS = {0x5156F5: "5156f5"}
LM_RECORD = 0x61BCA8
COUNTERS = 0x5F7270


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.15, 0.3, 0.5)), edge=0.2, slot0_rate=0.5)
    mover = case["units"][0]
    me = mover["owner"]
    tiles = list(sea.tiles_on_map())
    taken = {c["at"] for c in case["cities"]} | {mover["at"]}
    for _ in range(rng.choice((0, 2, 4, 7))):
        spot = rng.choice([t for t in tiles if t not in taken])
        taken.add(spot)
        case["cities"].append({"at": spot, "owner": me, "airport": False, "lifted": False, "flags": 0,
                               "size": 3, "routes": []})
        case["terrain"][spot] = rng.choice((0, 2, 2, 4))
    for c in case["cities"]:
        if rng.random() < 0.6:
            c["owner"] = me
    numbers = (1, 2, 2, 3, 4, 5, 9, 10, 17)
    for t in tiles:
        case["landmass_map"][t] = rng.choice(numbers)
    case["mask"] = rng.choice((0, 1, 2, 3, 0x80, 0x10, 0xFF, 0x12, 0x30, 0x0F))
    case["own_dist"] = rng.choice((0, 0, 0, 1, 2, 5))
    case["own_slot"] = rng.choice(list(range(0, 2 + len(case["cities"]))))
    case["body"] = rng.choice((0, 1, 2, 3, 4, 5, 9, 10, 17))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0x0C, 3))
    case["counters"] = [rng.choice((0, 0, 1, 2, 3, 4, 4, 5, 16, 17, 33)) for _ in range(21)]
    slots = list(range(1, 1 + len(case["cities"])))
    # Dead city slots and cities on another map inside the count.
    case["dead"] = sorted(rng.sample(slots, k=rng.choice((0, 0, 1, 2)) if len(slots) > 2 else 0))
    case["other_map"] = sorted(rng.sample(slots, k=rng.choice((0, 0, 1, 2)) if len(slots) > 2 else 0))
    case["work"] = 0xFF
    case["mission"] = 0
    case["goto"] = (-1, -1)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for lm, k in enumerate(case["counters"]):
        o.w(COUNTERS + rc.STRIDE * me + lm, k, "<B")
    o.w(rc.CITY_COUNT, 1 + len(case["cities"]), "<h")
    for slot in case["dead"]:
        o.w(sea.CITIES + 92 * slot + 0x56, 0, "<I")
    for slot in case["other_map"]:
        o.w(sea.CITIES + 92 * slot + 4, 1, "<h")
    locals_ = {
        0x168: mover["slot"], 0x8: case["mask"], 0x180: me, 0x38: case["own_dist"],
        0x3C: case["own_slot"], 0xFC: case["body"], 0xD0: mover["at"][0], 0xE4: mover["at"][1],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    base = au.UNITS + 40 * mover["slot"]
    after = (f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x},"
             f"{o.r(base + 0x14, '<h')},{o.r(base + 0x16, '<h')}")
    line = " ".join(map(str, [
        f"0x{case['mask']:x},{case['own_dist']},{case['own_slot']},{case['body']},{case['humans']},"
        f"0x{case['orders']:x}",
        "/".join(map(str, case["dead"])) or "-", "/".join(map(str, case["other_map"])) or "-",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        ",".join(map(str, case["counters"])), "->", stop, rc.enc_frame(o), after,
        "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5929)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-own.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-own-vectors.txt"))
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
        "probe": "tools/ai_ferry_own_check.py",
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
