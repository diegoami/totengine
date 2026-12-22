#!/usr/bin/env python3
"""The unit AI's direction loop, foreign-stack standing: `0x50ee31` from `0x519b27` to `0x519cc9` (#114).

Entered at `0x519b27` (the foreign-stack pre-checks passed, `tools/ai_foe_check.py`) from a sentinel frame with the neighbour tile `-0x17c`/`-0x70`, its owner `-0x74`,
the stack unit `-0x50`, the direction index `-0x5c`, the best score `-0x34` and the locals the block reads; stops at `0x519cc9` (the next block), at `0x51a01d` (the
stack is not a target) or at `0x518c2f` (the tile is skipped after taking an ally's city). Every callee runs natively except the AI's draw `0x554aa0`, which is the
case's draw, recorded.

What it does: a tile owner with no treaty bit 2 or 4 with this civ is skipped to `0x51a01d` unless it is among the civs present (`0x60765b`) and, for a role other than 6,
five times its reputation byte (`0x5f68c6`) plus the attitude (`0x4546ae`) plus `rand(0, 19)` less 10 is at most 50. A stack of one role 6 unit on a tile with such a
treaty, for a unit with attack, that stands next to a city of this civ (`0x42fffc`) is worth 60 (`-0x14`): it replaces the best (`-0x34`, `-0xf8` set, `-0xc4` the index, `-0x4c` 1,
`-0x60` 2) when it is higher and the tile is skipped.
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

ENTRY = 0x519B27
STOPS = {0x519CC9: "519cc9", 0x51A01D: "51a01d", 0x518C2F: "518c2f"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=0.2, edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    tids = sorted(au.UNIT_TYPES)
    tile = rng.choice(ring) if ring else here
    case["cities"] = [c for c in case["cities"] if c["at"] not in (here, tile)]
    owner = rng.choice((rng.randrange(8), rng.randrange(8), 15))
    if rng.random() < 0.85:
        for _ in range(rng.choice((1, 1, 2))):
            rc.add_unit(case, rng.choice(tids), rng.choice((owner if owner < 8 else 1, 1 + me % 7)), tile)
    for t in case["roles"]:
        if rng.random() < 0.4:
            case["roles"][t] = rng.choice((0, 1, 2, 3, 6, 6, 7))
    # A city of this civ next to the tile (the `0x42fffc` search), sometimes.
    near = [t for t in rc.neighbours(tile) if t in case["terrain"] and t not in (here, tile)]
    if near and rng.random() < 0.6:
        spot = rng.choice(near)
        case["cities"] = [c for c in case["cities"] if c["at"] != spot]
        case["cities"].append({"at": spot, "owner": rng.choice((me, me, rng.randrange(8))), "airport": False,
                               "lifted": False, "flags": 0, "size": 3, "routes": []})
    case["tile"] = tile
    case["tile_owner"] = owner
    case["role"] = rng.choice((6, 6, 0, 1, 2, 4, 5))
    case["mask"] = rng.choice((0xFF, 0xFF, 0, rng.randrange(256)))
    case["f34"] = rng.choice((-999, -999, rng.randrange(-40, 80), 60, 59, 61))
    case["i"] = rng.randrange(0, 8)
    case["attack_mover"] = rng.choice((0, 1, 3, 8))
    case["rep"] = [rng.choice((0, 1, 5, 10, 20, rng.randrange(256))) for _ in range(8)]
    case["att"] = [rng.choice((0, 10, 49, 50, 100, rng.randrange(256))) for _ in range(8)]
    case["rand_seq"] = [rng.choice((0, 5, 10, 19, rng.randrange(0, 20)))]
    for _ in range(4):
        a, b = rng.choice(sorted(case["words"]))
        case["words"][(a, b)] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 8, 0xC, 0xE, 0x10))
    if owner < 8 and rng.random() < 0.5:
        # Tune the standing score `5 * reputation + attitude + draw - 10` to the threshold 50 (the equalities).
        case["rep"][owner] = rng.randrange(0, 11)
        case["att"][owner] = max(0, min(255, 60 - 5 * case["rep"][owner] - case["rand_seq"][0] + rng.choice((-1, 0, 0, 1))))
    if owner < 8:
        case["words"][(me, owner)] = rng.choice((0, 1, 2, 3, 4, 5, 6, 0, 8, 0x10))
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
    mt = au.TYPES + 40 * mover["type"]
    o.w(mt + 0x0C, case["attack_mover"], "<B")
    o.w(0x60765B, case["mask"], "<B")
    for t in range(8):
        o.w(0x5F68C6 + 3348 * t, case["rep"][t], "<B")
        o.w(0x5F68E8 + 3348 * me + t, case["att"][t], "<B")
    head = -1
    for u in case["units"]:
        if u["at"] == tile:
            cur = u["slot"]
            while o.r(au.UNITS + 40 * cur + 0x1A, "<h") >= 0 and o.r(au.UNITS + 40 * cur + 0x1A, "<h") != cur:
                cur = o.r(au.UNITS + 40 * cur + 0x1A, "<h")
            head = cur
            break
    o.rand_seq = case["rand_seq"]
    locals_ = {0x17C: tile[0], 0x70: tile[1], 0x74: case["tile_owner"], 0x50: head, 0xE0: case["role"], 0x34: case["f34"],
               0x5C: case["i"], 0x168: mover["slot"], 0x180: me}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    hd = (f"{case['role']},{tile[0]},{tile[1]},{case['tile_owner']},{head},{case['f34']},{case['i']},0x{case['mask']:x},"
          f"{case['attack_mover']},{case['humans']}")
    env = "/".join(map(str, case["rep"])) + "," + "/".join(str(o.r(0x5F68E8 + 3348 * me + t, "<B")) for t in range(8))
    line = " ".join(map(str, [
        hd, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case), rc.enc_types(case),
        env, "/".join(map(str, case["rand_seq"])), "->", stop, rc.enc_frame(o), "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5981)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-hold.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-hold-vectors.txt"))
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
        "probe": "tools/ai_hold_check.py",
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
