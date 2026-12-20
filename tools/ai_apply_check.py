#!/usr/bin/env python3
"""The unit AI's apply-direction block: `0x50ee31` from `0x51aca2` to the epilogue `0x51b2ba` (#114).

Entered at `0x51aca2` (every walk the role blocks end on, `-0xc4` the chosen direction) from a sentinel frame with
the unit `-0x168`, the direction `-0xc4`, its tile `-0xd0`/`-0xe4` and the locals `-0x144`/`-0x12c` the finishing
block reads (`tools/ai_tail_check.py`, which this block runs into); stops at the epilogue `0x51b2ba`. The spend-all-movement
`0x56cddc` is recorded; every other callee runs natively.

Direction 8 clears the step byte (`+0xd`) and the orders and finishes. Any other direction adds the tables
`0x5d1600`/`0x5d1610` to the tile (the column wrapped, `0x566ae2`); when the tile is on the map (`0x4030f0`) and the
unit's type may stand on it (`0x57073a`) the unit takes go-to orders `0x1c` with that destination, else orders `0xff`
and its movement is spent; the finishing block follows.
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
import ai_tail_check as tail  # noqa: E402

ENTRY = 0x51ACA2
STOPS = {0x51B2BA: "51b2ba"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = tail.random_case(rng)
    mover = case["units"][0]
    spot = rng.choice([t for t in sea.tiles_on_map() if t[0] < 3 or t[0] > 16 or t[1] < 3 or t[1] > 16]
                      + [mover["at"]] * 6)
    if spot not in {c["at"] for c in case["cities"]} and not any(u["at"] == spot for u in case["units"][1:]):
        mover["at"] = spot
        case["goto"] = rng.choice((case["goto"], spot))
    case["dir"] = rng.choice(list(range(9)) + [8, 0, 1, 2, 3, 4, 5, 6, 7])
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0x0C, 0x0C, 1, 3, 0x1C))
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0A, mover["spent"], "<B")
    o.w(base + 0x06, case["flags6"], "<H")
    o.w(base + 0x0D, 0x55, "<B")
    o.w(tail.MOVE_BYTE, case["move_byte"], "<B")
    o.w(au.TYPES + 40 * mover["type"] + 9, case["domain"], "<B")
    role = o.r(au.TYPES + 40 * mover["type"] + 0x12, "<B")
    roles = tail.stack_roles(o, case)
    allowance = o.call(0x568DA2, mover["slot"]) & 0xFF
    locals_ = {0x168: mover["slot"], 0xC4: case["dir"], 0xD0: mover["at"][0], 0xE4: mover["at"][1],
               0x144: case["f144"], 0x12C: case["f12c"]}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    after = (f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x},0x{o.r(base + 0x06, '<H'):x},"
             f"{o.r(base + 0x0A, '<B')},0x{o.r(base + 0x0D, '<B'):x},{o.r(base + 0x14, '<h')},{o.r(base + 0x16, '<h')}")
    line = " ".join(map(str, [
        f"{case['dir']},{case['domain']},{role},{case['move_byte']},{case['f144']},{case['f12c']}",
        rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_types(case),
        f"0x{case['orders']:x},0x{case['flags6']:x},{mover['spent']},{case['goto'][0]},{case['goto'][1]},0x{case['mission']:x},{allowance}",
        "/".join(map(str, roles)), "->", stop, rc.enc_frame(o), after, "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5962)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-apply.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-apply-vectors.txt"))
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
        "probe": "tools/ai_apply_check.py",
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
