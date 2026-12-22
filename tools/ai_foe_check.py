#!/usr/bin/env python3
"""The unit AI's direction loop, foreign-stack pre-checks: `0x50ee31` from `0x519949` to `0x519b27` (#114).

Entered at `0x519949` (after the territory score, `tools/ai_terr_check.py`) from a sentinel frame with the neighbour tile `-0x17c`/`-0x70`, its owner `-0x74`, the
stack unit `-0x50` and the locals the checks read; stops at `0x519b27` (the checks passed), at `0x51a65f` (an empty tile), at `0x51a634` (a stack of the unit's own civ) or at
`0x518c2f` (the tile is skipped). Every callee runs natively.

What it does: an empty tile (`-0x50` negative) goes on to the empty-tile scoring (`0x51a65f`); a tile of the unit's own civ takes the unit type's defense off the score
(`0x51a634`). A foreign stack sets `-0x118 = 1` and `-0xa8 = 0`; it is skipped by a unit with `-0x154`, by a role 7 type, by a sea transport (`-0x144` is 2 and the type's
hold byte is set) that has attack 2 or less against a land stack, or whose stack of two or more units would not be beaten (the stack head's defense below its attack and
its attack above the head's defense); and an own tile that is ocean for a land unit (`-0x144` clear) whose type lacks flag 4.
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

ENTRY = 0x519949
STOPS = {0x519B27: "519b27", 0x51A65F: "51a65f", 0x51A634: "51a634", 0x518C2F: "518c2f"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3, 0.5)), edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    tids = sorted(au.UNIT_TYPES)
    tile = rng.choice(ring) if ring else here
    case["cities"] = [c for c in case["cities"] if c["at"] not in (here, tile)]
    if rng.random() < 0.85:
        owner = rng.choice((me, rng.randrange(8), rng.randrange(8)))
        for _ in range(rng.choice((1, 1, 2, 3))):
            rc.add_unit(case, rng.choice(tids), owner, tile)
    for _ in range(rng.choice((0, 0, 1, 2))):
        rc.add_unit(case, rng.choice(tids), me, here)
    case["stats"] = {t: (rng.randrange(0, 9), rng.randrange(0, 9)) for t in tids}
    for t in case["roles"]:
        if rng.random() < 0.3:
            case["roles"][t] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 0x15))
    case["tile"] = tile
    case["f154"] = rng.choice((0, 0, 0, 1))
    case["f144"] = rng.choice((0, 0, 1, 2, 2, 2))
    case["attack_mover"] = rng.choice((0, 1, 2, 3, 4, 8))
    case["defense_mover"] = rng.choice((0, 1, 2, 3, 4, 8))
    case["hold_mover"] = rng.choice((0, 0, 1, 4))
    case["flags_mover"] = rng.choice((0, 4, 0x10, 0x14, 0x80, 0x84))
    case["terrain"][here] = rng.choice((au.OCEAN, 0, 2, 4, 2))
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
    tile = case["tile"]
    base = au.UNITS + 40 * mover["slot"]
    for t, (a, d) in case["stats"].items():
        o.w(au.TYPES + 40 * t + 0x0C, a, "<B")
        o.w(au.TYPES + 40 * t + 0x0D, d, "<B")
    mt = au.TYPES + 40 * mover["type"]
    o.w(mt + 0x0C, case["attack_mover"], "<B")
    o.w(mt + 0x0D, case["defense_mover"], "<B")
    o.w(mt + 0x11, case["hold_mover"], "<B")
    o.w(mt + 0x04, case["flags_mover"], "<B")
    head = -1
    for u in case["units"]:
        if u["at"] == tile:
            cur = u["slot"]
            while o.r(au.UNITS + 40 * cur + 0x1A, "<h") >= 0 and o.r(au.UNITS + 40 * cur + 0x1A, "<h") != cur:
                cur = o.r(au.UNITS + 40 * cur + 0x1A, "<h")
            head = cur
            break
    owner = o.r(sea.TILE_BASE + sea.stored(*tile) * 6 + 5, "<B") >> 4
    kinds = sorted({u["type"] for u in case["units"]})
    stats = "+".join(
        f"{t}:{o.r(au.TYPES + 40 * t + 0x0C, '<b')}:{o.r(au.TYPES + 40 * t + 0x0D, '<b')}:{o.r(au.TYPES + 40 * t + 0x11, '<b')}:"
        f"{o.r(au.TYPES + 40 * t + 0x04, '<B')}" for t in kinds)
    locals_ = {0x17C: tile[0], 0x70: tile[1], 0x74: owner, 0x50: head, 0x154: case["f154"], 0x144: case["f144"],
               0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0], 0xE4: mover["at"][1]}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    hd = f"{case['f154']},{case['f144']},{tile[0]},{tile[1]},{owner},{head},{case['humans']}"
    line = " ".join(map(str, [
        hd, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_types(case), stats, "->", stop,
        rc.enc_frame(o)]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5980)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-foe.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-foe-vectors.txt"))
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
        "probe": "tools/ai_foe_check.py",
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
