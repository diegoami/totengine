#!/usr/bin/env python3
"""The unit AI's direction loop, best-direction update and the pick after the loop: `0x50ee31` from `0x51aade` and from `0x51abec` (#114).

Entered at `0x51aade` (a tile's score is done, the end of the loop body) from a sentinel frame with the score `-0x14`, the tile row `-0x70`, `-0x118`,
`-0xa8`, the best score `-0x34`, the best raw `-0xf8` and the direction index `-0x5c`; stops at `0x518c2f` (the loop goes on). Entered at `0x51abec` (the loop
is done) with `-0x4c`, `-0x60`, `-0xc4`, `-0x34`, `-0xf8`, `-0xa0`, `-0x8c`; stops at `0x51aca2` (apply the direction) or at `0x51b0d0` (the finishing block). The
moves left `0x568f99(unit)` are the vector's input; every callee runs natively.

What it does (the update): a tile in the first or last row gives a third of the score; with `-0x118` set, a unit with fewer moves left than the move unit
`0x5f5eb8` that is not on a city tile (`0x57042e`) multiplies the score by its cost sum (`0x56b64b` mode 0) over its attack sum clamped to 1..99 (mode 3). A
score above `-0x34` becomes the best (`-0xc4` the index, `-0x4c` `-0x118`, `-0x60` `-0xa8`); `-0xf8` keeps the largest unscaled score. The pick: a chosen move
that leaves fewer moves than the move unit less `-0x60`, or a best score that is not the largest unscaled one, gives direction 8 (and clears `-0x4c`);
`-0xa0` with `-0x4c` clear finishes the turn; `-0x8c` with `-0x4c` clear gives direction 8; the mission byte becomes `0x39`.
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

ENTRIES = (0x51AADE, 0x51ABEC)
STOPS = {0x518C2F: "518c2f", 0x51ACA2: "51aca2", 0x51B0D0: "51b0d0"}
MOVE_BYTE = 0x5F5EB8
MOVES = 0x568F99


class Original(rc.Original):
    ENTRY = ENTRIES[0]
    STOPS = STOPS


def random_case(rng, entry):
    case = rc.base_case(rng, ocean_share=0.3, edge=0.2, slot0_rate=0.5)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    tids = sorted(au.UNIT_TYPES)
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    tile = rng.choice(ring) if ring else here
    if rng.random() < 0.3:
        tile = (tile[0], rng.choice((0, 19)))
    case["cities"] = [c for c in case["cities"] if c["at"] not in (here, tile)]
    if rng.random() < 0.2 and tile in case["terrain"]:
        case["cities"].append({"at": tile, "owner": rng.randrange(8), "airport": False, "lifted": False, "flags": 0,
                               "size": 3, "routes": []})
    for _ in range(rng.choice((0, 0, 1, 2, 3))):
        rc.add_unit(case, rng.choice(tids), me, here)
    case["stats"] = {t: (rng.choice((rng.randrange(0, 9), rng.randrange(0, 9), rng.randrange(60, 128))), rng.choice((rng.randrange(0, 12), rng.randrange(60, 128)))) for t in tids}
    case["entry"] = entry
    case["tile"] = tile
    case["mover_spent"] = rng.choice((0, 0, 1, 2, 3, 6, 9, 20, 30))
    case["move"] = rng.choice((1, 2, 3, 3, 4, 6))
    case["score"] = rng.randrange(-40, 80)
    case["f118"] = rng.choice((0, 1, 1))
    case["fa8"] = rng.choice((0, 1, 5))
    case["f34"] = rng.choice((-999, -999, rng.randrange(-40, 80), case["score"], case["score"] // 3))
    case["ff8"] = rng.choice((-999, rng.randrange(-40, 80), case["score"], case["f34"]))
    case["i"] = rng.randrange(0, 8)
    case["f4c"] = rng.choice((0, 1))
    case["f60"] = rng.choice((0, 0, 1, 2, 5))
    case["fc4"] = rng.choice((8, rng.randrange(0, 8)))
    case["fa0"] = rng.choice((0, 0, 1))
    case["f8c"] = rng.choice((0, 0, 1))
    if entry == 0x51ABEC and rng.random() < 0.5:
        case["ff8"] = case["f34"]
    case["rand_seq"] = [0]
    mates = [u for u in case["units"][1:] if u["at"] == here]
    if mates and all(u["slot"] != 0 for u in case["units"]) and rng.random() < 0.3:
        # A stack mate of the mover in slot 0 (the mover's stack is walked by the block).
        rc.move_to_low_slot(case, rng.choice(mates), 0)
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
    base = au.UNITS + 40 * mover["slot"]
    for t, (a, c) in case["stats"].items():
        o.w(au.TYPES + 40 * t + 0x0C, a, "<B")
        o.w(au.TYPES + 40 * t + 0x10, c, "<B")
    o.w(base + 0x0A, case["mover_spent"], "<B")
    o.w(MOVE_BYTE, case["move"], "<B")
    tile = case["tile"]
    moves = o.call(MOVES, mover["slot"]) & 0xFFFFFFFF
    moves = moves - (1 << 32) if moves >= 1 << 31 else moves
    locals_ = {0x14: case["score"], 0x70: tile[1], 0x17C: tile[0], 0x118: case["f118"], 0xA8: case["fa8"],
               0x34: case["f34"], 0xF8: case["ff8"], 0x5C: case["i"], 0x4C: case["f4c"], 0x60: case["f60"],
               0xC4: case["fc4"], 0xA0: case["fa0"], 0x8C: case["f8c"], 0x168: mover["slot"], 0x180: me}
    positions = rc.stack_positions(o, case)
    kinds = sorted({u["type"] for u in case["units"]})
    costs = "+".join(f"{t}:{o.r(au.TYPES + 40 * t + 0x0C, '<b')}:{o.r(au.TYPES + 40 * t + 0x10, '<b')}" for t in kinds)
    o.ENTRY = case["entry"]
    stop = o.run_part(locals_)
    hd = (f"{case['entry']:x},{case['score']},{tile[0]},{tile[1]},{case['f118']},{case['fa8']},{case['f34']},{case['ff8']},"
          f"{case['i']},{case['f4c']},{case['f60']},{case['fc4']},{case['fa0']},{case['f8c']},{case['move']},{moves},"
          f"{case['humans']}")
    line = " ".join(map(str, [
        hd, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_types(case), costs, "->", stop,
        rc.enc_frame(o), f"0x{o.r(base + 0x0E, '<B'):x}"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5979)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-pick.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-pick-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    slot0: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng, ENTRIES[len(lines) % 2])
        tally(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_pick_check.py",
        "entries": [hex(e) for e in ENTRIES],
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
