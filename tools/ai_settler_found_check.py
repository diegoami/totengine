#!/usr/bin/env python3
"""The unit AI's settler section, found-city-aboard block: `0x50ee31` from `0x51696c` to `0x516a6e` (#114).

Entered at `0x51696c` (after the site look, `tools/ai_settler_site_check.py`) from a sentinel frame with the
unit `-0x168` and its tile `-0xd0`/`-0xe4`; stops at `0x516a6e` (the next block) or `0x51b175` (the orders
were set; a `jmp` to the shared tail `0x51add9`). Nothing is stubbed.

What it does: a unit standing on a landing-table "-2" tile (`0x5706e4`; a land unit aboard a ship) whose
flag byte has a bit of `0x34`, of a type whose advanced byte (`+0x24`) has bit `0x10` and that is the type id
1 or has role 5 with advanced bit `0x20`, gets orders `0x08` (found a city) and the mission byte `+0xe = 0x2a`.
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
import ai_settler_dest_check as sd  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x51696C
STOPS = {0x516A6E: "516a6e", 0x51B175: "51b175"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=0.4, edge=0.1, slot0_rate=0.5)
    mover = case["units"][0]
    case["advanced"][1] = rng.choice((0, 0x10, 0x30, 0x20))
    case["roles"][1] = rng.choice((0, 1, 5))
    mover["type"] = rng.choice((1, 1, 20, 21, 22, 23, 30))
    for t in (20, 21, 22, 23, 30):
        case["advanced"][t] = rng.choice((0, 0x10, 0x30, 0x20, 0x10, 0x30))
        case["roles"][t] = rng.choice((0, 1, 5, 5, 3))
    case["terrain"][mover["at"]] = rng.choice((au.OCEAN, 2, au.OCEAN))
    case["landing"] = {t: rng.choice((0, 0xFE, 0xFE)) for t in range(16)}
    case["flags"] = rng.choice((0, 0x04, 0x10, 0x20, 0x34, 0x01, 0x40, 0x24))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 3))
    case["work"] = 0xFF
    case["mission"] = 0
    case["goto"] = (-1, -1)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    off = sea.TILE_BASE + sea.stored(*mover["at"]) * 6 + 1
    o.w(off, o.r(off, "<B") | case["flags"], "<B")
    locals_ = {0x168: mover["slot"], 0xD0: mover["at"][0], 0xE4: mover["at"][1]}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    base = au.UNITS + 40 * mover["slot"]
    after = f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x}"
    types = rc.j(f"{t}:{case['advanced'][t]:x}:{case['roles'][t]:x}" for t in sorted({u['type'] for u in case['units']}))
    landing = ",".join(f"{case['landing'][t]:x}" for t in range(16))
    line = " ".join(map(str, [
        f"{case['humans']}", rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o),
        rc.enc_words(case), types + ";" + landing, "->", stop, rc.enc_frame(o), after]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5934)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-settler-found.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-settler-found-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    lines = []
    slot0 = {"live": 0, "mover": 0, "stack_mate": 0}
    for _ in range(args.count):
        case = random_case(rng)
        sd.count_slot0(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_settler_found_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "slot0": slot0,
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
