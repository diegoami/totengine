#!/usr/bin/env python3
"""The unit AI's direction loop, empty-tile scoring: `0x50ee31` from `0x51a65f` to `0x51a76d` (#114).

Entered at `0x51a65f` (an empty neighbour tile, `tools/ai_foe_check.py`) from a sentinel frame with the neighbour tile `-0x17c`/`-0x70`, its owner `-0x74`,
the score `-0x14`, `-0xa0` and `-0x8c`; stops at `0x51a76d` (the tile's terms are added) or at `0x518c2f` (the tile is skipped). Every callee runs natively.

What it does: a city tile (`0x57042e`) of another civ that has a treaty bit 2, 4 or 8 with this civ is skipped when its reputation (`0x5f68c6`) is at most 6, when the
treaty lacks bit `0x10` or has bit 8; a city tile of a civ with no such treaty (or a reputation above 6 with bit `0x10` and no bit 8) sets the score to 999 and clears
`-0xa0` and `-0x8c`. A goody hut (`0x57093f`) adds 20. A tile that is no city tile or is the civ's own goes straight to the hut test.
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

ENTRY = 0x51A65F
STOPS = {0x51A76D: "51a76d", 0x518C2F: "518c2f"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.2, slot0_rate=0.5)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    tile = rng.choice(ring) if ring else here
    case["cities"] = [c for c in case["cities"] if c["at"] not in (here, tile)]
    owner = rng.choice((me, rng.randrange(8), rng.randrange(8)))
    if rng.random() < 0.6:
        case["cities"].append({"at": tile, "owner": owner, "airport": False, "lifted": False, "flags": 0, "size": 3,
                               "routes": []})
    case["tile"] = tile
    case["tile_owner"] = owner
    case["score"] = rng.randrange(-20, 30)
    case["fa0"] = rng.choice((0, 1))
    case["f8c"] = rng.choice((0, 1))
    case["rep"] = [rng.choice((0, 5, 6, 7, 10, 100, rng.randrange(256))) for _ in range(8)]
    case["seed"] = rng.randrange(0, 0x10000)
    case["hut_mask"] = rng.choice((1, 1, 1, 0))
    case["hut_search"] = rng.random() < 0.3
    for _ in range(4):
        a_, b_ = rng.choice(sorted(case["words"]))
        case["words"][(a_, b_)] = rng.choice((0, 2, 4, 6, 8, 0xC, 0x10, 0x14, 0x12, 0x18, 0x1E))
    if owner != me:
        case["words"][(me, owner)] = rng.choice((0, 2, 4, 6, 8, 0x10, 0x12, 0x14, 0x16, 0x18, 0x1E, 1, 0x11))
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
    o.w(0x5F5ED6, case["hut_mask"], "<B")
    o.w(0x6705A8, case["seed"], "<H")
    if case["hut_search"]:
        # Look for a seed whose pattern puts a goody hut on the tile (`0x57093f`), as the original's would.
        for seed in range(case["seed"], case["seed"] + 300):
            o.w(0x6705A8, seed & 0xFFFF, "<H")
            if o.call(0x57093F, tile[0], tile[1], 0) & 0xFF:
                case["seed"] = seed & 0xFFFF
                break
    for t in range(8):
        o.w(0x5F68C6 + 3348 * t, case["rep"][t], "<B")
    locals_ = {0x17C: tile[0], 0x70: tile[1], 0x74: case["tile_owner"], 0x14: case["score"], 0xA0: case["fa0"],
               0x8C: case["f8c"], 0x168: mover["slot"], 0x180: me}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    hd = f"{tile[0]},{tile[1]},{case['tile_owner']},{case['score']},{case['seed']},{case['hut_mask']},{case['humans']}"
    line = " ".join(map(str, [
        hd, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case), rc.enc_types(case),
        "/".join(map(str, case["rep"])), "->", stop, rc.enc_frame(o)]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5984)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-empty.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-empty-vectors.txt"))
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
        "probe": "tools/ai_empty_check.py",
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
