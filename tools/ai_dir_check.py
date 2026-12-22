#!/usr/bin/env python3
"""The unit AI's direction loop, direction penalty: `0x50ee31` from `0x519484` to `0x519547` (#114).

Entered at `0x519484` (the tile score is done, `tools/ai_score_check.py`) from a sentinel frame with the unit `-0x168`, the score `-0x14`,
the direction index `-0x5c` and `-0x144`; stops at `0x519547`. The AI's random draw `0x554aa0(lo, hi)` is the case's draw, recorded.

What it does: an air unit (`-0x144` is 1) throws away the score for `rand(0, 2)`. A unit whose step byte (`+0xd`) is not negative
loses twice the square of the turn between its last step and this direction (the absolute difference of the step byte and the index, folded
at 4 to `8 - d`).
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

ENTRY = 0x519484
STOPS = {0x519547: "519547"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=0.3, edge=0.1, slot0_rate=0.5)
    case["step"] = rng.choice((0xFF, 0xFF, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0x80, 0x7F))
    case["i"] = rng.randrange(0, 8)
    case["score"] = rng.randrange(-20, 30)
    case["f144"] = rng.choice((0, 1, 1, 2))
    case["rand_seq"] = [rng.randrange(0, 4) for _ in range(2)]
    case["work"] = 0xFF
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 0x0D, case["step"], "<B")
    o.rand_seq = case["rand_seq"]
    locals_ = {0x168: mover["slot"], 0x14: case["score"], 0x5C: case["i"], 0x144: case["f144"]}
    stop = o.run_part(locals_)
    line = " ".join(map(str, [
        f"{case['step']},{case['i']},{case['score']},{case['f144']}", "/".join(map(str, case["rand_seq"])), "->", stop,
        rc.enc_frame(o), "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5977)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-dir.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-dir-vectors.txt"))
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
        "probe": "tools/ai_dir_check.py",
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
