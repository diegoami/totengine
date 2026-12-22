#!/usr/bin/env python3
"""The unit AI's direction loop, tile score: `0x50ee31` from `0x518e9b` (and from `0x518ff4`) to `0x519484` (#114).

Entered at `0x518e9b` (the tile passed the gate, `tools/ai_tile_check.py`) or at `0x518ff4` (the general score) from a sentinel frame
with the neighbour tile `-0x17c`/`-0x70`, its owner `-0x74`, terrain `-0x164`, the stack unit `-0x50` and the locals the score reads; stops at `0x519484`
(the base score `-0x14` is done) or at `0x518c2f` (the tile is skipped). The AI's random draw `0x554aa0(lo, hi)` is the case's draw, recorded
(`rand:lo:hi`); every other callee runs natively.

What it does: a stack of the civ's own on a tile with no city and no flag `0x40` alone (bits `0x42`) is skipped when it counts 2 or more. The score `-0x14`
starts at 0: a unit with `-0x154` set draws 0..4 (a foreign neighbour of an ocean-edge tile skips it); a unit with `+0xb` clear and `-0x7c` not 10
draws 0..2 minus the terrain's cost table `0x5d11f0` (twice for role 0) or defense `0x5d11f1`; else it draws 0..4 and, on a tile holding its own
civ's unit, adds the role's term of the stack counters `0x56b64b`/`0x56b92f` (a threatened tile `0x570f15 & 0x43 == 1` with a foreign neighbour
`0x56b0d3` takes the other table of terms); on any other tile a role below 6 adds four times the terrain's defense and the others the
distance terms of its nearest city `-0x84`.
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

ENTRIES = (0x518E9B, 0x518FF4)
STOPS = {0x519484: "519484", 0x518C2F: "518c2f"}
MOVE_BYTE = 0x5F5EB8


class Original(rc.Original):
    ENTRY = ENTRIES[0]
    STOPS = STOPS


def random_case(rng, entry):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    tids = sorted(au.UNIT_TYPES)
    tile = rng.choice(ring) if ring else here
    case["cities"] = [c for c in case["cities"] if c["at"] not in (here, tile)]
    if rng.random() < 0.15:
        case["cities"].append({"at": tile, "owner": rng.randrange(8), "airport": False, "lifted": False, "flags": 0,
                               "size": 3, "routes": []})
    elif rng.random() < 0.8:
        owner = rng.choice((me, me, rng.randrange(8)))
        for _ in range(rng.choice((1, 1, 2, 3))):
            rc.add_unit(case, rng.choice(tids), owner, tile)
    for t in ring:
        if rng.random() < 0.15 and t != tile and t not in {c["at"] for c in case["cities"]}:
            rc.add_unit(case, rng.choice(tids), rng.randrange(8), t)
    for t in case["roles"]:
        if rng.random() < 0.5:
            case["roles"][t] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 0x15))
    case["tile_bits"] = rng.choice((0, 0, 0x40, 0x02, 0x42, 0x80, 0x10, 0x20, 0x04, 0x40 | 0x10, 0x01, 0x41, 0x43))
    if rng.random() < 0.5 and tile != here:
        case["terrain"][tile] = rng.randrange(0, 11)
    # The units' attack, defense and cost bytes differ from type to type (the stack sums read them).
    case["stats"] = {t: (rng.randrange(0, 9), rng.randrange(0, 9), rng.randrange(0, 12)) for t in tids}
    case["entry"] = entry
    case["tile"] = tile
    case["role"] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 0x15, 0, 1, 2, 4, 5, 6))
    case["f154"] = rng.choice((0, 0, 0, 1))
    case["f7c"] = rng.choice((10, 3, 3, 0))
    case["f178"] = rng.choice((0, 1, 2, 3, 3, 4, 6))
    case["f84"] = rng.choice((-1, 0, *range(1, len(case["cities"]) + 1), *range(1, len(case["cities"]) + 1)))
    case["f3c"] = rng.choice((-1, 0, *range(1, len(case["cities"]) + 1), case["f84"]))
    case["b13"] = rng.choice((0, 0, 1, 5))
    case["move"] = rng.choice((1, 2, 3, 3, 4, 6))
    case["rand_seq"] = [rng.randrange(0, 6) for _ in range(4)]
    focus = rng.random()
    if focus < 0.08 and tile != here:
        # The distance terms: a role above 5 on a tile of no own stack, its nearest city one or two steps away.
        case["units"] = [u for u in case["units"] if u["at"] != tile]
        case["placement"] = [u["slot"] for u in case["units"]]
        steps = [t for t in rc.neighbours(tile) if t in case["terrain"]]
        steps += [t for s in steps for t in rc.neighbours(s) if t in case["terrain"]]
        spots = [t for t in steps if t not in (here, tile) and all(u["at"] != t for u in case["units"])
                 and t not in {c["at"] for c in case["cities"]}]
        if spots:
            spot = rng.choice(spots)
            case["cities"].append({"at": spot, "owner": rng.randrange(8), "airport": False, "lifted": False, "flags": 0,
                                   "size": 3, "routes": []})
            case["f84"] = len(case["cities"])
            case["f3c"] = rng.choice((-1, 0))
            case["f178"] = rng.choice((1, 2, 3))
            case["role"] = rng.choice((6, 7, 0x15))
            case["f154"] = 0
            case["entry"] = 0x518FF4
            if rng.random() < 0.5:
                # A short move unit and the tile's `0x10` bit: the two-step term's cost test.
                case["tile_bits"] = 0x10
                case["move"] = 1
    elif focus < 0.18 and tile != here and tile not in {c["at"] for c in case["cities"]}:
        # A threatened own stack: up to two units of the unit's role and one of the role it looks for, a foreign unit beside it.
        case["units"] = [u for u in case["units"] if u["at"] != tile]
        case["placement"] = [u["slot"] for u in case["units"]]
        role, partner = rng.choice(((0, 1), (1, 0), (2, 4), (4, 2)))
        first, second = rng.sample(tids, 2)
        case["roles"][first], case["roles"][second] = role, partner
        kinds = [first] * rng.choice((0, 1, 1, 2)) + [second] * rng.choice((0, 1, 1))
        for kind in kinds or [second]:
            rc.add_unit(case, kind, me, tile)
        beside = [t for t in rc.neighbours(tile) if t in case["terrain"] and t != here
                  and all(u["at"] != t for u in case["units"])]
        if beside:
            rc.add_unit(case, rng.choice(tids), 1 + me % 7, rng.choice(beside))
        case["tile_bits"] = 0x01
        case["role"] = role
        case["f154"] = 0
        case["entry"] = 0x518FF4
    stack = [u for u in case["units"][1:] if u["at"] == tile]
    if stack and all(u["slot"] != 0 for u in case["units"]) and rng.random() < 0.4:
        # A unit of the tile's stack in slot 0 (head or not, as the placement links them).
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
    tile = case["tile"]
    for t, (a, d, c) in case["stats"].items():
        o.w(au.TYPES + 40 * t + 0x0C, a, "<B")
        o.w(au.TYPES + 40 * t + 0x0D, d, "<B")
        o.w(au.TYPES + 40 * t + 0x10, c, "<B")
    if case["tile_bits"]:
        # Extra improvement bits on the tile (`0x570f15`): bit `0x40`, the city-tile pattern `0x02`, the `0x10` and others.
        off = sea.TILE_BASE + sea.stored(*tile) * 6 + 1
        o.w(off, o.r(off, "<B") | case["tile_bits"], "<B")
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0B, case["b13"], "<B")
    o.w(MOVE_BYTE, case["move"], "<B")
    head = -1
    for u in case["units"]:
        if u["at"] == tile:
            cur = u["slot"]
            while o.r(au.UNITS + 40 * cur + 0x1A, "<h") >= 0 and o.r(au.UNITS + 40 * cur + 0x1A, "<h") != cur:
                cur = o.r(au.UNITS + 40 * cur + 0x1A, "<h")
            head = cur
            break
    owner = o.r(sea.TILE_BASE + sea.stored(*tile) * 6 + 5, "<B") >> 4
    terrain = o.r(sea.TILE_BASE + sea.stored(*tile) * 6, "<B") & 15
    kinds = sorted({u["type"] for u in case["units"]})
    costs = "+".join(f"{t}:{o.r(au.TYPES + 40 * t + 0x0C, '<b')}:{o.r(au.TYPES + 40 * t + 0x10, '<b')}" for t in kinds)
    t0, t1 = o.r(0x5D11F0 + 24 * terrain, "<b"), o.r(0x5D11F1 + 24 * terrain, "<b")
    o.rand_seq = case["rand_seq"]
    locals_ = {0x17C: tile[0], 0x70: tile[1], 0x74: owner, 0x164: terrain, 0x50: head, 0xE0: case["role"],
               0x154: case["f154"], 0x7C: case["f7c"], 0x178: case["f178"], 0x84: case["f84"], 0x3C: case["f3c"],
               0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0], 0xE4: mover["at"][1]}
    positions = rc.stack_positions(o, case)
    o.ENTRY = case["entry"]
    stop = o.run_part(locals_)
    hd = (f"{case['entry']:x},{case['role']},{case['f154']},{case['f7c']},{case['f178']},{case['f84']},{case['f3c']},"
          f"{case['b13']},{case['move']},{tile[0]},{tile[1]},{owner},{terrain},{head},{case['humans']},{t0},{t1}")
    line = " ".join(map(str, [
        hd, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), costs, "/".join(map(str, case["rand_seq"])), "->", stop, rc.enc_frame(o), "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5976)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-score.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-score-vectors.txt"))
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
        "probe": "tools/ai_score_check.py",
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
