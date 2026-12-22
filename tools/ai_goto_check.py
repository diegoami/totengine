#!/usr/bin/env python3
"""The unit AI's go-to block: `0x50ee31` from `0x518349` to `0x518588` (#114).

Entered at `0x518349` (after the settler section, `tools/ai_settler_city_check.py`) from a sentinel frame with the
locals the block reads: the role `-0xe0`, `-0x128`, `-0x90`, the unit `-0x168`, its civ `-0x180` and its tile
`-0xd0`/`-0xe4`; stops at `0x518588` (the next block), at `0x5125a8` (the sea-domain stack pass, which the block asks
for again once) or at `0x51b0e9` (the finishing block). Every callee runs natively.

What it does: a unit on go-to orders (`0x0c`), not a role 2 unit with a foreign neighbour (`0x56b0d3`) and with
`-0x128` clear, sets `-0xc0` to 1. A destination within distance 1 (`0x566c40`) whose tile is held by another civ
(`0x570599`) is a hostile or war-footed stop: a role 4 unit with a stack above 1 and `-0x90` clear clears its orders
and goes back to the sea-domain pass (`-0x90 = 1`); a treaty (`0x5f68c8`, bits `0xe`) with the holder clears `-0xc0` and the
orders unless it is a role 7 unit whose destination holds a city (`0x57042e`). A destination farther away
sets `-0xa0` to 1 and clears `-0xc0` for a role below 5 with a foreign neighbour. A set `-0xc0` finishes the turn.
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
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x518349
STOPS = {0x518588: "518588", 0x5125A8: "5125a8", 0x51B0E9: "51b0e9"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.6, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    tiles = list(sea.tiles_on_map())
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    near = [here] + ring
    # The tiles across the seam (a wrapping world's distance is short, a flat one's is not).
    seam = [(x2, y2) for x2 in (here[0] + 18, here[0] - 18, here[0] + 19, here[0] - 19, here[0] + 17, here[0] - 17)
            for y2 in (here[1], here[1] + 1, here[1] - 1) if (x2, y2) in case["terrain"]]
    case["goto"] = rng.choice((here, *near, *near, *seam, *seam, tuple(rng.choice(tiles)), (-1, -1)))
    case["cities"] = [c for c in case["cities"] if c["at"] != here]
    holder = rng.choice((me, rng.randrange(8), rng.randrange(8), None))
    if holder is not None and case["goto"] in case["terrain"] and case["goto"] != here:
        if rng.random() < 0.45 and case["goto"] not in {c["at"] for c in case["cities"]}:
            case["cities"].append({"at": case["goto"], "owner": holder, "airport": False, "lifted": False,
                                   "flags": 0, "size": 3, "routes": []})
        elif rng.random() < 0.8:
            for _ in range(rng.choice((1, 1, 2))):
                rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), holder, case["goto"])
    for t in ring:
        if rng.random() < 0.15 and t not in {c["at"] for c in case["cities"]}:
            rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), rng.randrange(8), t)
    for _ in range(rng.choice((0, 0, 1, 2))):
        rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), me, here)
    case["orders"] = mover["orders"] = rng.choice((0x0C, 0x0C, 0x0C, 0x0C, 0xFF, 3))
    case["role"] = rng.choice((2, 2, 4, 4, 5, 7, 7, 1, 0, 3, 6, 0x15))
    if holder is not None and rng.random() < 0.5:
        # A treaty bit (`0xe`) with the holder of the destination, and a stack to go with a role 4 unit.
        case["words"][(me, holder)] = rng.choice((0x0, 0x2, 0x4, 0x8, 0x2008, 0x200C, 0x10, 0x2))
        if rng.random() < 0.5:
            case["role"] = rng.choice((4, 4, 7))
            for _ in range(rng.choice((1, 2))):
                rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), me, here)
    case["flat"] = int(rng.random() < 0.3)
    case["f128"] = rng.choice((0, 0, 0, 1))
    case["f90"] = rng.choice((0, 0, 1))
    case["work"] = 0xFF
    mates = [u for u in case["units"][1:] if u["at"] == mover["at"]]
    if mates and rng.random() < 0.25 and all(u["slot"] != 0 for u in case["units"]):
        rc.move_to_low_slot(case, rng.choice(mates), 0)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for c in case["cities"]:
        # The city lookup `0x57042e` needs an owner nibble on the city tile.
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    if case["flat"]:
        # A flat world (`0x607638` bit `0x8000`): the columns do not wrap.
        o.w(0x607638, o.r(0x607638, "<H") | 0x8000, "<H")
    locals_ = {0xE0: case["role"], 0x128: case["f128"], 0x90: case["f90"],
               0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0], 0xE4: mover["at"][1]}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    base = au.UNITS + 40 * mover["slot"]
    line = " ".join(map(str, [
        f"{case['role']},{case['f128']},{case['f90']},{case['humans']},{case['flat']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), f"{case['goto'][0]},{case['goto'][1]}", f"0x{case['orders']:x}", "->", stop,
        rc.enc_frame(o), f"0x{o.r(base + 0x11, '<B'):x}"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5971)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-goto.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-goto-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_goto_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "count": args.count,
        "seed": args.seed,
        "vectors_sha256": hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text("\n".join(lines) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "vectors_sha256"}))
    print("sha256", report["vectors_sha256"][:16], "…")


if __name__ == "__main__":
    main()
