#!/usr/bin/env python3
"""The unit AI's direction loop, stack capture: `0x50ee31` from `0x519cc9` to the loop's next tile `0x518c2f` (#114).

Entered at `0x519cc9` (after the foreign-stack standing, `tools/ai_hold_check.py`) from a sentinel frame with the neighbour tile `-0x17c`/`-0x70`, its owner `-0x74`,
the stack unit `-0x50` and the locals the block reads; stops at `0x518c2f` (every path ends there). The capture `0x4a7eb3(unit, civ)` is recorded
(`capture:unit:civ`), the AI's draw `0x554aa0(0, 7)` is the case's draw, recorded; every other callee runs natively (the hostility `0x45485b` included).

What it does: a role 6 unit with `-0xf4` set (not 5) skips the tile when the owner has a treaty bit 2 or 4 with this civ; any other role skips unless `-0xf4`
is clear and the role is 0. A role 6 unit or one at its nearest city (`-0x3c` = `-0x84`) with the byte `0x607658` below 3, and a stack whose unit has
orders 2, needs a civ present (`0x60765b`) that this civ treats as hostile. A land unit (`-0x144` clear) then wants the tile owner to be absent from the civs present or
to be at peace with at least one (`0x45485b`), no civ present to hold a city on the landmass `-0xfc` (`0x5f6e70`), a stack of one, no city on the tile, and a draw of 0, or
a nearest city `-0x84` whose owner is present: the stack is captured (`0x4a7eb3(-0x50, civ)`).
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

ENTRY = 0x519CC9
STOPS = {0x518C2F: "518c2f"}
CAPTURE = 0x4A7EB3


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._capture, begin=CAPTURE, end=CAPTURE)

    def _capture(self, cpu, _address, _size, _):
        self.log.append(f"capture:{self._arg(cpu, 1)}:{self._arg(cpu, 2)}")
        self._return(cpu, 0)


def random_case(rng):
    case = rc.base_case(rng, ocean_share=0.2, edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    tids = sorted(au.UNIT_TYPES)
    tile = rng.choice(ring) if ring else here
    case["cities"] = [c for c in case["cities"] if c["at"] not in (here, tile)]
    owner = rng.randrange(8)
    forced = rng.random() < 0.45
    if rng.random() < 0.9:
        for _ in range(1 if forced and rng.random() < 0.85 else rng.choice((1, 1, 1, 2))):
            rc.add_unit(case, rng.choice(tids), owner, tile)
    if rng.random() < 0.15:
        case["cities"].append({"at": tile, "owner": owner, "airport": False, "lifted": False, "flags": 0, "size": 3,
                               "routes": []})
    n = len(case["cities"])
    case["tile"] = tile
    case["tile_owner"] = owner
    case["role"] = rng.choice((6, 6, 0, 0, 1, 2, 5))
    case["f4"] = rng.choice((0, 0, 0, 5, 1, 3))
    case["f84"] = rng.choice((-1, 0, *range(1, n + 1), *range(1, n + 1)))
    case["f3c"] = rng.choice((-1, 0, *range(1, n + 1), case["f84"], case["f84"]))
    case["fc"] = rng.randrange(0, 6)
    case["f144"] = rng.choice((0, 0, 0, 1, 2))
    case["mask"] = rng.choice((0xFF, 0xFF, 0xFE, 0, rng.randrange(256)))
    case["b658"] = rng.choice((0, 1, 2, 3, 4, 7))
    case["orders_head"] = rng.choice((2, 2, 0xFF, 3))
    case["counts"] = [rng.choice((0, 0, 0, 1, 3)) for _ in range(8)]
    case["att"] = [[rng.choice((0, 10, 49, 50, 100, rng.randrange(256))) for _ in range(8)] for _ in range(8)]
    case["rand_seq"] = [rng.choice((0, 0, 1, 7, rng.randrange(0, 8)))]
    for _ in range(10):
        a_, b_ = rng.choice(sorted(case["words"]))
        case["words"][(a_, b_)] = rng.choice((0, 1, 2, 4, 5, 6, 8, 9, 0xC, 0x2000, 0x2001, 0x10, 0x2005))
    if owner != me:
        case["words"][(me, owner)] = rng.choice((0, 2, 4, 6, 1, 5, 0, 0x2001))
    if forced:
        # Aim at the capture: a land unit of a seizing role in a fortified single-unit stack, and every gate open.
        case["role"] = rng.choice((0, 0, 6))
        case["f4"] = 0
        case["f144"] = 0
        case["orders_head"] = 2
        case["counts"] = [0] * 8
        case["f3c"] = case["f84"]
        case["b658"] = rng.choice((3, 4, 7, 0, 1))
        case["mask"] = rng.choice((0xFF, 0xFF, 0xFF, 0xFE))
        case["cities"] = [c for c in case["cities"] if c["at"] != tile]
        n = len(case["cities"])
        case["f84"] = case["f3c"] = rng.choice((-1, 0, *range(1, n + 1)))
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
    o.w(0x60765B, case["mask"], "<B")
    o.w(0x607658, case["b658"], "<B")
    for a_ in range(8):
        o.w(0x5F6E70 + 3348 * a_ + case["fc"], case["counts"][a_], "<B")
        for b_ in range(8):
            o.w(0x5F68E8 + 3348 * a_ + b_, case["att"][a_][b_], "<B")
    head = -1
    for u in case["units"]:
        if u["at"] == tile:
            cur = u["slot"]
            while o.r(au.UNITS + 40 * cur + 0x1A, "<h") >= 0 and o.r(au.UNITS + 40 * cur + 0x1A, "<h") != cur:
                cur = o.r(au.UNITS + 40 * cur + 0x1A, "<h")
            head = cur
            break
    if head >= 0:
        o.w(au.UNITS + 40 * head + 0x11, case["orders_head"], "<B")
    o.rand_seq = case["rand_seq"]
    locals_ = {0x17C: tile[0], 0x70: tile[1], 0x74: case["tile_owner"], 0x50: head, 0xE0: case["role"], 0xF4: case["f4"],
               0x84: case["f84"], 0x3C: case["f3c"], 0xFC: case["fc"], 0x144: case["f144"], 0x168: mover["slot"],
               0x180: me}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    hd = (f"{case['role']},{case['f4']},{case['f84']},{case['f3c']},{case['fc']},{case['f144']},{tile[0]},{tile[1]},"
          f"{case['tile_owner']},{head},0x{case['mask']:x},{case['b658']},{case['orders_head']},{case['humans']}")
    env = "/".join(map(str, case["counts"])) + "," + "/".join(str(v) for row in case["att"] for v in row)
    line = " ".join(map(str, [
        hd, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case), rc.enc_types(case),
        env, "/".join(map(str, case["rand_seq"])), "->", stop, rc.enc_frame(o), "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5982)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-seize.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-seize-vectors.txt"))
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
        "probe": "tools/ai_seize_check.py",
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
