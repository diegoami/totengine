#!/usr/bin/env python3
"""The unit AI's walk set-up: `0x50ee31` from `0x518a71` to the direction loop `0x518c2a` (#114).

Entered at `0x518a71` (the walk the role blocks fall into, `tools/ai_join_check.py`) from a sentinel frame with the locals the
block reads; stops at `0x518c2a` (the loop's start, `-0x5c = 0` written). Every callee runs natively.

What it does: it resets `-0x34` and `-0xf8` to -999, the direction `-0xc4` to 8, `-0x64` and `-0x4c` to 0. A role 4 unit (`-0xe0`) with
`-0x38` set whose stack counts above 1 (`0x56b64b(unit, 2)`) on go-to orders (`0x0c`) sets `-0xa0`. A foreign unit that is not allied beside
the unit on the same kind of terrain (`0x56b1d3`) clears the unit's step byte (`+0xd = 0xff`); else `-0x64` is 1 unless `-0xa0`
is set, and 0 in a scenario (`0x607640` bit `0x80`, `0x5f5e50` bit 8). A role 1 unit takes role 0 when the best type `-0x104` attacks
above its defense and the landmass mark byte (`0x5f7170`) lacks bit `0x10`, or when it attacks at least as much as it defends and `-0xf4` is clear.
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

ENTRY = 0x518A71
STOPS = {0x518C2A: "518c2a"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3, 0.6)), edge=0.25, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    case["cities"] = [c for c in case["cities"] if c["at"] != here]
    for t in ring:
        if rng.random() < 0.25 and t not in {c["at"] for c in case["cities"]}:
            rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), rng.choice((me, rng.randrange(8))), t)
    for _ in range(rng.choice((0, 0, 1, 2))):
        rc.add_unit(case, rng.choice(sorted(au.UNIT_TYPES)), me, here)
    case["orders"] = mover["orders"] = rng.choice((0x0C, 0x0C, 0xFF, 3))
    case["role"] = rng.choice((4, 4, 1, 1, 2, 5, 0))
    case["f38"] = rng.choice((0, 1, 1, 2))
    case["fa0"] = rng.choice((0, 0, 1))
    case["f104"] = rng.choice(sorted(au.UNIT_TYPES))
    case["attack"] = rng.randrange(0, 9)
    case["defense"] = rng.choice((case["attack"], case["attack"], rng.randrange(0, 9), max(0, case["attack"] - 1),
                                  case["attack"] + 1))
    case["ff4"] = rng.choice((0, 0, 1, 2))
    case["fc"] = rng.randrange(0, 6)
    case["mark"] = rng.choice((0, 0x10, 0x01, 0x11, rng.randrange(256)))
    case["gw"] = rng.choice((0, 0x80, 0x80, 0x1000)) | 0
    case["opt"] = rng.choice((0, 8, 8, 0x8000, 0x7FF7))
    case["work"] = 0xFF
    mates = [u for u in case["units"][1:] if u["at"] == mover["at"]]
    if mates and rng.random() < 0.25 and all(u["slot"] != 0 for u in case["units"]):
        rc.move_to_low_slot(case, rng.choice(mates), 0)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0D, 0x55, "<B")
    o.w(au.TYPES + 40 * case["f104"] + 0x0C, case["attack"], "<B")
    o.w(au.TYPES + 40 * case["f104"] + 0x0D, case["defense"], "<B")
    o.w(0x5F7170 + 3348 * me + case["fc"], case["mark"], "<B")
    o.w(0x607640, case["gw"], "<H")
    o.w(0x5F5E50, case["opt"], "<H")
    locals_ = {0xE0: case["role"], 0x38: case["f38"], 0xA0: case["fa0"], 0x104: case["f104"], 0xF4: case["ff4"],
               0xFC: case["fc"], 0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0], 0xE4: mover["at"][1]}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    head = (f"{case['role']},{case['f38']},{case['fa0']},{case['ff4']},{case['fc']},{case['attack']},{case['defense']},"
            f"0x{case['mark']:x},0x{case['gw']:x},0x{case['opt']:x},{case['humans']}")
    line = " ".join(map(str, [
        head, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), f"0x{case['orders']:x}", "->", stop, rc.enc_frame(o),
        f"0x{o.r(base + 0x0D, '<B'):x}"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5974)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-walk.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-walk-vectors.txt"))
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
        "probe": "tools/ai_walk_check.py",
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
