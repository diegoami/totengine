#!/usr/bin/env python3
"""The unit AI's direction loop, tile gate: `0x50ee31` from `0x518c32` to `0x518e9b` (#114).

Entered at `0x518c32` (the loop test; `-0x5c` is the direction index) from a sentinel frame with the locals the gate reads; stops at
`0x518e9b` (the tile passed the gate), at `0x518c2f` (the tile is skipped: the loop goes on with the next index) or at `0x51abec` (all eight
directions done). Every callee runs natively.

What it does: the neighbour tile (the table offsets, column wrapped, `-0x17c`/`-0x70`) must be on the map and landable for the unit's type
(`0x57073a`). It reads the tile's owner `-0x74` (`0x570169`), terrain `-0x164` and the ocean flag `-0x68`; an ocean tile is skipped unless
`-0x144` is not 0. `-0x50` is the first unit of the tile's stack (`0x5691ed`) that is last in its stack or has a type role below 5. A unit with `-0x158`
set and `-0x144` clear on a tile with no such unit skips a tile where a foreign unit stands next to it (`0x56b307`: no city there, `0x56b1d3`)
unless `-0x9c` has bit 2 or the tile is ocean; an ocean tile with a unit of another civ is skipped for `-0x144` clear; a sea unit (`-0x144` is 2)
on land is skipped unless the tile holds a unit of another civ, `-0x7c` is 10 and `-0x9c` lacks bit 8.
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

ENTRY = 0x518C32
STOPS = {0x518E9B: "518e9b", 0x518C2F: "518c2f", 0x51ABEC: "51abec"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3, 0.6)), edge=0.3, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    case["cities"] = [c for c in case["cities"] if c["at"] != here]
    tids = sorted(au.UNIT_TYPES)
    for t in ring:
        if rng.random() < 0.4 and t not in {c["at"] for c in case["cities"]}:
            owner = rng.choice((me, me, rng.randrange(8)))
            for _ in range(rng.choice((1, 1, 2, 3))):
                rc.add_unit(case, rng.choice(tids), owner, t)
    for t in ring:
        if rng.random() < 0.1 and t not in {c["at"] for c in case["cities"]}:
            case["cities"].append({"at": t, "owner": rng.randrange(8), "airport": False, "lifted": False, "flags": 0,
                                   "size": 3, "routes": []})
    for _ in range(rng.choice((0, 0, 1))):
        rc.add_unit(case, rng.choice(tids), me, here)
    case["i"] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 8))
    case["f144"] = rng.choice((0, 0, 1, 2, 2))
    case["f158"] = rng.choice((0, 1, 1))
    case["f9c"] = rng.choice((0, 2, 8, 10, 0x40, 1))
    case["f7c"] = rng.choice((10, 10, 3, 0))
    for t in case["roles"]:
        if rng.random() < 0.5:
            case["roles"][t] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 0x15))
    if case["i"] < 8 and all(u["slot"] != 0 for u in case["units"]):
        # A unit of the gated tile's stack in slot 0 (head or not, as the placement links them).
        target = rc.neighbours(here)[case["i"]]
        stack = [u for u in case["units"][1:] if u["at"] == target]
        if stack and rng.random() < 0.5:
            rc.move_to_low_slot(case, rng.choice(stack), 0)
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
    locals_ = {0x5C: case["i"], 0x144: case["f144"], 0x158: case["f158"], 0x9C: case["f9c"], 0x7C: case["f7c"],
               0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0], 0xE4: mover["at"][1]}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    head = (f"{case['i']},{case['f144']},{case['f158']},{case['f9c']},{case['f7c']},{case['humans']}")
    line = " ".join(map(str, [
        head, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), "->", stop, rc.enc_frame(o)]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5975)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-tile.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-tile-vectors.txt"))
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
        "probe": "tools/ai_tile_check.py",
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
