#!/usr/bin/env python3
"""The unit AI's ferry ring-search stack scan: `0x50ee31` from `0x5137ff` to `0x513b77` (#114).

Entered at `0x5137ff` (a ring tile accepted by the gate, `tools/ai_ring_gate_check.py`) from a sentinel
frame whose locals are the role mask `-8`, the nearest city `-0x84` and its landmass `-0x100`, the unit
`-0x168` and its civ `-0x180`, the tile `-0x17c`/`-0x70` and the hostile flag `-0x130`; stops at
`0x513b77` (the scoring block) or `0x513629` (the next ring tile).

What it does: the tile's landmass `-0x174` (`0x5701d1`) is read and the flags `-0xd8`, `-0x140` and
`-0xbc` start at 0. With mask bit `0x80` and the tile on the nearest city's landmass the unit's stack is
walked from its head (`0x56909a`/`0x568fdf`): a unit whose type role is 7 sets `-0x40` to its home city
(byte `+0x12`, 255 none), the last one winning; none leaves `-0x40` the nearest city of the civ to the
tile (`0x42fffc`), at least 0. `-0x140` is 1 unless the unit's mission byte `+0xe` is `0x33`; it drops to
0 when that city shares the landmass and lies within 16 steps of the nearest city (`0x566dad`), when
the nearest city is the civ's own and smaller than 8 or within 16 steps of it, and when the nearest
city is one of its trade partners. Without mask bit `0x80`, a set `-0x130` goes on to the next tile.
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

ENTRY = 0x5137FF
STOPS = {0x513B77: "513b77", 0x513629: "513629"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.1, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    for _ in range(rng.choice((0, 1, 2, 3))):
        rc.add_unit(case, rng.choice(tids), me, mover["at"], home=rng.choice((0xFF, 0, 1, 2, 3, 4)))
    ring = [t for t in rc.neighbours(mover["at"]) if t in case["terrain"]]
    case["tile"] = rng.choice(ring) if ring else mover["at"]
    case["mask"] = rng.choice((0x80, 0x80, 0x80, 0x81, 0x83, 0x01, 0x02, 0, 0x20))
    live = len(case["cities"])
    case["nearest"] = rng.choice([-1, 0] + list(range(1, live + 1)) * 3)
    case["same_landmass"] = rng.random() < 0.7
    case["hostile"] = rng.choice((0, 0, 1))
    case["mission"] = rng.choice((0, 0x33, 0x33, 0x41, 0x49))
    case["near_lm"] = case["landmass_map"][case["tile"]] if case["same_landmass"] else rng.choice((1, 2, 3, 4, 5, 0))
    if case["nearest"] < 0:
        case["near_lm"] = -1  # the prologue's "no city" landmass
    # Cities close to the tile, far from each other (rows 0..1 and 18..19: the 16-step test goes both
    # ways), or anywhere.
    mode = rng.choice(("close", "far", "far", "any"))
    taken = {mover["at"]} | {u["at"] for u in case["units"]}
    tiles = list(sea.tiles_on_map())
    if mode == "close":
        for c in case["cities"]:
            c["at"] = rng.choice([t for t in rc.neighbours(case["tile"]) + [case["tile"]]
                                  if t in case["terrain"]] + [c["at"]])
    elif mode == "far":
        rows = [t for t in tiles if t[1] <= 1] + [t for t in tiles if t[1] >= 18]
        for k, c in enumerate(case["cities"]):
            pool = [t for t in rows if (t[1] <= 1) == (k % 2 == 0)]
            c["at"] = rng.choice(pool)
        if rng.random() < 0.6 and case["cities"]:
            case["cities"][0]["owner"] = me
            case["cities"][0]["size"] = rng.choice((7, 8, 8, 9, 12))
            if rng.random() < 0.6:
                case["nearest"] = 1
                case["near_lm"] = case["landmass_map"][case["tile"]]
    placed = []
    for c in case["cities"]:
        if c["at"] in placed or c["at"] in taken:
            c["at"] = next(t for t in tiles if t not in placed and t not in taken)
        placed.append(c["at"])
        case["terrain"][c["at"]] = rng.choice((0, 2, 2, 4))
    for c in case["cities"]:
        if rng.random() < 0.5:
            case["landmass_map"][c["at"]] = case["near_lm"] if case["near_lm"] >= 0 else 1
        if mode == "far" and rng.random() < 0.5:
            c["routes"] = []
    if mode == "far" and rng.random() < 0.6:
        case["mission"] = rng.choice((0, 0x41, 0x49))
    for t in set(case["roles"]):
        if rng.random() < 0.4:
            case["roles"][t] = 7
    if rng.random() < 0.2:
        boundary(rng, case)
    case["orders"] = 0xFF
    low.low_unit(rng, case, low.stack_mates(case), 0.25)
    return case


def steps(a, b):
    """`0x566dad`: the distance between two tiles on the wrapping 20-wide map."""
    x = abs(a[0] - b[0])
    x = min(x, 20 - x)
    y = abs(a[1] - b[1])
    half = (x + y) >> 1
    return x - ((half - y + 1) >> 1) if y < x else y - ((half - x + 1) >> 1)


def boundary(rng, case):
    """Every flag of `-0x140` left at 1 but the 16-step and size-8 tests: a caravan whose home is a
    city 15, 16 or 17 steps from the own nearest city of size 7 or 8."""
    mover = case["units"][0]
    me = mover["owner"]
    tiles = list(sea.tiles_on_map())
    taken = {mover["at"]} | {u["at"] for u in case["units"]}
    while len(case["cities"]) < 2:
        spot = next(t for t in tiles if t not in taken and t not in {c["at"] for c in case["cities"]})
        case["cities"].append({"at": spot, "owner": rng.randrange(1, 8), "airport": False,
                               "lifted": False, "flags": 0, "size": 3, "routes": []})
    first, second = case["cities"][0], case["cities"][1]
    for _ in range(400):
        a, b = rng.choice(tiles), rng.choice(tiles)
        if a != b and not {a, b} & taken and steps(a, b) in (15, 16, 17):
            first["at"], second["at"] = a, b
            break
    first.update(owner=me, size=rng.choice((7, 8)), routes=[])
    second["routes"] = []
    for c in case["cities"]:
        case["terrain"][c["at"]] = 2
    lm = case["landmass_map"][case["tile"]]
    case["landmass_map"][first["at"]] = case["landmass_map"][second["at"]] = lm
    case["nearest"], case["near_lm"] = 1, lm
    case["mask"] = rng.choice((0x80, 0x81))
    case["mission"] = rng.choice((0, 0x41))
    case["roles"][mover["type"]] = 7
    mover["home"] = 2


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    locals_ = {
        0x8: case["mask"], 0x84: case["nearest"], 0x100: case["near_lm"], 0x168: mover["slot"],
        0x180: me, 0x17C: case["tile"][0], 0x70: case["tile"][1], 0x130: case["hostile"],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    line = " ".join(map(str, [
        f"0x{case['mask']:x},{case['nearest']},{case['near_lm']},{case['hostile']},{case['tile'][0]},"
        f"{case['tile'][1]},0x{case['mission']:x},{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), "->", stop, rc.enc_frame(o)]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5922)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ring-scan.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ring-scan-vectors.txt"))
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
        "probe": "tools/ai_ring_scan_check.py",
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
