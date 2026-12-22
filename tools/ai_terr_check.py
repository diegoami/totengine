#!/usr/bin/env python3
"""The unit AI's direction loop, territory score: `0x50ee31` from `0x519547` to `0x519949` (#114).

Entered at `0x519547` (after the direction penalty, `tools/ai_dir_check.py`) from a sentinel frame with the neighbour tile `-0x17c`/`-0x70`, its owner
`-0x74`, the stack unit `-0x50`, the score `-0x14` and the locals the block reads; stops at `0x519949` (the territory score is done) or at `0x518c2f` (the tile is
skipped). Every callee runs natively.

What it does: on an empty tile that is not ocean for a unit whose type role is below 5: within 3 of the nearest city `-0x84` (`-0x178`), a
city of another civ that has a treaty bit 2 or 4 with this one, no alliance (bit 8) and either bit 4 or an attitude (`0x4546ae`) below 50 sets
`-0xc0` and adds 5 when the tile is farther from it than `-0x178` (and `-0x178` is at most 2), skips the tile when nearer and takes 5 when
equally far. A tile claimed by another civ (`0x57024c`) with such a treaty skips the tile when the treaty bit is 4, the reputation is within 6 of the pair
counter and `-0xc0` is clear, and otherwise costs 5 (3 more on a tile with improvements bits `0x1c`) unless the attitude is 50 or more. The tile owner's
alliance bit 8 costs 6.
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

ENTRY = 0x519547
STOPS = {0x519949: "519949", 0x518C2F: "518c2f"}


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
    n = len(case["cities"])
    for t in case["roles"]:
        if rng.random() < 0.5:
            case["roles"][t] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7))
    case["tile"] = tile
    if rng.random() < 0.85 and tile != here:
        case["terrain"][tile] = rng.choice((0, 2, 4))
    if rng.random() < 0.8:
        case["roles"][mover["type"]] = rng.choice((0, 1, 2, 3, 4))
    case["head"] = -1 if rng.random() < 0.85 else 0
    case["f178"] = rng.choice((0, 1, 2, 3, 3, 4))
    case["f84"] = rng.choice((-1, 0, *range(1, n + 1), *range(1, n + 1), *range(1, n + 1)))
    case["score"] = rng.randrange(-10, 20)
    case["quality"] = rng.choice((0, 0, me, rng.randrange(8), rng.randrange(8)))
    case["owner"] = rng.choice((me, rng.randrange(8), rng.randrange(8), 15))
    case["att"] = rng.choice((0, 10, 49, 50, 51, 100, rng.randrange(256)))
    case["rep"] = [rng.choice((0, 5, 10, 20, 100, 255, rng.randrange(256))) for _ in range(8)]
    case["pair"] = [rng.choice((0, -3, 3, 5, 10, 20, rng.randrange(-128, 128))) for _ in range(8)]
    owners = []
    if 1 <= case["f84"] <= n:
        owners.append(case["cities"][case["f84"] - 1]["owner"])
    if case["quality"]:
        owners.append(case["quality"])
    for t in owners:
        if rng.random() < 0.6:
            case["rep"][t] = max(0, min(255, case["pair"][me] if False else case["pair"][t] + 6 + rng.choice((-1, 0, 0, 1))))
    for _ in range(3):
        a, b = rng.choice(sorted(case["words"]))
        case["words"][(a, b)] = rng.choice((0, 4, 6, 2, 8, 0xC, 0xE, 4, 6, 0x2004, 0x2002))
    for t in owners + [case["owner"]]:
        if t < 8 and rng.random() < 0.7:
            case["words"][(me, t)] = rng.choice((0, 4, 6, 2, 8, 0xC, 4, 6, 4, 0x10, 0x14))
    case["tile_bits"] = rng.choice((0, 0, 0x04, 0x08, 0x10, 0x14, 0x1C, 0x20))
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
    o.w(off + 2, (case["quality"] << 5) | 0x0B, "<B")
    for t in range(8):
        o.w(0x5F68C6 + 3348 * t, case["rep"][t], "<B")
        o.w(0x5F68F0 + 3348 * me + t, case["pair"][t] & 0xFF, "<B")
        o.w(0x5F68E8 + 3348 * me + t, case["att"] if t % 2 else (case["att"] + 40) & 0xFF, "<B")
    atts = [o.r(0x5F68E8 + 3348 * me + t, "<B") for t in range(8)]
    locals_ = {0x17C: tile[0], 0x70: tile[1], 0x74: case["owner"], 0x50: case["head"], 0x14: case["score"],
               0x178: case["f178"], 0x84: case["f84"], 0x168: mover["slot"], 0x180: me}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    hd = (f"{case['f178']},{case['f84']},{case['score']},{tile[0]},{tile[1]},{case['owner']},{case['head']},"
          f"{case['quality']},{case['humans']}")
    env = ("/".join(map(str, case["rep"])) + "," + "/".join(map(str, case["pair"])) + "," + "/".join(map(str, atts)))
    line = " ".join(map(str, [
        hd, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), env, "->", stop, rc.enc_frame(o)]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5978)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-terr.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-terr-vectors.txt"))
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
        "probe": "tools/ai_terr_check.py",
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
