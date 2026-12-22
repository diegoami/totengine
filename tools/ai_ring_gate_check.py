#!/usr/bin/env python3
"""The unit AI's ferry ring-search tile gate: `0x50ee31` from `0x513629` to `0x5137ff` (#114).

The ring search walks the eight neighbours of the unit's tile (the offset tables `0x5d1600`/`0x5d1610`,
index `-0x5c`) and lets a tile through to the scoring block (`0x5137ff`) only when it passes the gate
this probe runs: the wrapped column (`0x566ae2`) and row are on the map (`0x4030f0`), the tile is not
ocean (`0x57012c`), the unit's type may stand on it (`0x57073a`: the type's advanced byte `+0x24` bit
`0x10`, else the landing table of the tile's terrain is not -2), no foreign unit holds it (`0x57054f`,
the owner byte of a tile with a unit), and an own stack there has fewer than two units (`0x5691ed` and
the stack counter `0x56b64b`). It then computes `-0x130`: 1 when the nearest city `-0x84` is another
civ's, has treaty bit 4 with this civ (`0x5f68c8`) and the nearest distance `-0x178` is at most 3.

Entered at `0x513629` from a sentinel frame whose locals are the loop index `-0x5c` (the previous
index: -1 starts the scan), the unit slot `-0x168`, its civ `-0x180`, its tile `-0xd0`/`-0xe4`, the
nearest city `-0x84` and its distance `-0x178`; stops at `0x5137ff` (a tile accepted) or `0x514287` (the
loop ended). Every callee runs natively.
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
import airlift_paradrop_check as ap  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x513629
STOPS = {0x5137FF: "5137ff", 0x514287: "514287"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def low_unit(rng, case, pool, rate):
    """With probability `rate`, move one unit of `pool` to unit slot 0 when no unit holds it."""
    if rng.random() < rate:
        pool = list(pool)
        if pool and all(u["slot"] != 0 for u in case["units"]):
            rc.move_to_low_slot(case, rng.choice(pool), 0)


def stack_mates(case):
    """The other units on the mover's tile."""
    mover = case["units"][0]
    return [u for u in case["units"][1:] if u["at"] == mover["at"]]


def tally(slot0, case):
    """Count the case by who holds unit slot 0 (`dead_units`: slots that hold no live unit on the active map)."""
    gone = set(case.get("dead_units", ()))
    for u in case["units"]:
        if u["slot"] == 0 and u["slot"] not in gone:
            who = ("mover" if u is case["units"][0] else
                   "stack_mate" if u["at"] == case["units"][0]["at"] else "other_tile")
            slot0[who] = slot0.get(who, 0) + 1
            slot0["live"] = slot0.get("live", 0) + 1


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3, 0.5)), slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    # Units around the mover: own and foreign stacks on the ring tiles.
    ring = [t for t in rc.neighbours(mover["at"]) if t in case["terrain"]]
    ring += [(t[0] % 20, t[1]) for t in rc.neighbours(mover["at"]) if 0 <= t[1] < 20 and (t[0] % 20, t[1]) in case["terrain"]]
    tids = sorted(au.UNIT_TYPES)
    for _ in range(rng.choice((0, 1, 2, 3, 4, 5))):
        if not ring:
            break
        spot = rng.choice(ring)
        owner = rng.choice((me, me, rng.randrange(0, 8)))
        for _ in range(rng.choice((1, 1, 2, 3))):
            rc.add_unit(case, rng.choice(tids), owner, spot,
                        home=rng.choice((0xFF, 0xFF, 1, 2, 3)))
    case["start"] = rng.choice((-1, -1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7))
    case["nearest"] = rng.choice([-1, 0, 1 + len(case["cities"]), 3 + len(case["cities"])]
                                 + list(range(1, 1 + len(case["cities"]))) * 2)
    case["near_dist"] = rng.choice((0, 1, 2, 3, 3, 4, 7))
    if rng.random() < 0.5:
        # Open the -0x130 gate: a foreign nearest city under a peace-bit word, close by.
        live = [i for i, c in enumerate(case["cities"]) if c["owner"] != me]
        if live:
            case["nearest"] = 1 + rng.choice(live)
            owner = case["cities"][case["nearest"] - 1]["owner"]
            case["words"][(me, owner)] = rng.choice((0x4, 0x4, 0x6, 0x2004, 0x14))
            case["near_dist"] = rng.choice((0, 1, 2, 3, 3, 4))
    low_unit(rng, case, case["units"][1:], 0.25)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    locals_ = {
        0x5C: case["start"], 0x168: mover["slot"], 0x180: me,
        0xD0: mover["at"][0], 0xE4: mover["at"][1],
        0x84: case["nearest"], 0x178: case["near_dist"],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    line = " ".join(map(str, [
        f"{case['start']},{case['nearest']},{case['near_dist']},{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), "->", stop, rc.enc_frame(o)]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5921)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ring-gate.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ring-gate-vectors.txt"))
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
        "probe": "tools/ai_ring_gate_check.py",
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
