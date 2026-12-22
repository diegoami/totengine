#!/usr/bin/env python3
"""The unit AI's direction loop, landing and airbase terms: `0x50ee31` from `0x51a76d` to `0x51a820` (#114).

Entered at `0x51a76d` (the empty-tile scoring is done, `tools/ai_empty_check.py`) from a sentinel frame with the neighbour tile `-0x17c`/`-0x70`, its owner `-0x74`,
the stack unit `-0x50`, the score `-0x14` and the locals the terms read; stops at `0x51a820` (the terms are added) or at `0x518c2f` (the tile is skipped). The water body of
the home city `0x4359f9(-0x3c, 0, 0)` is the vector's input; every other callee runs natively.

What it does: a sea unit (`-0x144` is 2) with `-0x38` set on a tile that holds no unit or one of its own civ adds 10 to the score when the tile's landmass (`0x5701d1`) is the
water body of the home city; an air unit (`-0x144` is 1) skips a tile with an airbase (`0x5704a5`) of another civ that holds no unit.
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
from ai_ring_gate_check import tally  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x51A76D
STOPS = {0x51A820: "51a820", 0x518C2F: "518c2f"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.3, 0.6)), edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    tids = sorted(au.UNIT_TYPES)
    tile = rng.choice(ring) if ring else here
    case["cities"] = [c for c in case["cities"] if c["at"] not in (here, tile)]
    owner = rng.choice((me, rng.randrange(8), rng.randrange(8)))
    f144 = rng.choice((0, 1, 1, 2, 2, 2))
    if rng.random() < (0.2 if f144 == 1 else 0.5):
        rc.add_unit(case, rng.choice(tids), owner, tile)
    n = len(case["cities"])
    case["tile"] = tile
    case["tile_owner"] = owner
    case["f38"] = rng.choice((0, 1, 1))
    case["f144"] = f144
    case["f3c"] = rng.choice((0, *range(1, n + 1), *range(1, n + 1)))
    case["score"] = rng.randrange(-20, 30)
    case["nibble"] = rng.choice((15, 0, 1, 2, 3, me, rng.randrange(8)))
    case["tile_bits"] = rng.choice((0, 0x42, 0x42, 0x42, 0x02, 0x40, 0x01))
    if rng.random() < 0.5:
        # The tile shares the home city's landmass number (the water body test).
        case["same_water"] = True
    case["work"] = 0xFF
    case["orders"] = mover["orders"] = 0xFF
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for c in case["cities"]:
        # The city lookup `0x57042e` needs an owner nibble on the city tile.
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    tile = case["tile"]
    off = sea.TILE_BASE + sea.stored(*tile) * 6
    if case["tile_bits"]:
        o.w(off + 1, o.r(off + 1, "<B") | case["tile_bits"], "<B")
    if case["tile"] not in {c["at"] for c in case["cities"]}:
        # The tile's owner (`0x570169`, what an airbase answers with).
        o.w(off + 5, (case["nibble"] << 4) | (o.r(off + 5, "<B") & 15), "<B")
    water = o.call(0x4359F9, case["f3c"], 0, 0) & 0xFFFFFFFF
    water = water - (1 << 32) if water >= 1 << 31 else water
    if case.get("same_water") and water >= 0:
        o.w(off + 3, water & 0xFF, "<B")
    head = -1
    for u in case["units"]:
        if u["at"] == tile:
            head = u["slot"]
            break
    locals_ = {0x17C: tile[0], 0x70: tile[1], 0x74: case["tile_owner"], 0x50: head, 0x14: case["score"], 0x38: case["f38"],
               0x144: case["f144"], 0x3C: case["f3c"], 0x168: mover["slot"], 0x180: me}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    hd = (f"{tile[0]},{tile[1]},{case['tile_owner']},{head},{case['score']},{case['f38']},{case['f144']},{case['f3c']},"
          f"{water},{case['humans']}")
    line = " ".join(map(str, [
        hd, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_types(case), "->", stop,
        rc.enc_frame(o)]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5985)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-shore.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-shore-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    slot0: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        tally(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_shore_check.py",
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
