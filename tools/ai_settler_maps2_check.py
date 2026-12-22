#!/usr/bin/env python3
"""The unit AI's settler section, multi-map transit block: `0x50ee31` from `0x516d97` to `0x517000` (#114).

Entered at `0x516a6e` (after the found-aboard orders, `tools/ai_settler_found_check.py`) from a sentinel frame
with the unit `-0x168`, its civ `-0x180`, its tile `-0xd0`/`-0xe4`, its map `-0x10c` and the landmass-like
`-0xfc`; stops at `0x516d97` (the next block) or the exit `jmp`s `0x51b170`/`0x51b16b`/`0x51b166`. Nothing is
stubbed: the transit routines `0x57393c`, `0x573e89`, `0x574505`, `0x573c1f`, `0x5743e3`, `0x5704fa`,
`0x571fa0`, `0x572cbd` and the CRT `rand()` `0x5b11d0` run natively over the harness's world, whose map-link
table (`0x5f5380`, count `0x5f5a94`) is EMPTY: the engine has one map. The probe's job is to show what the block
does then, over random units, types (the map word `+0x20`, masks `0x5f4722`/`0x5f4715`) and tiles.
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

ENTRY = 0x516D97
STOPS = {0x517000: "517000", 0x51B161: "51b161", 0x51B15C: "51b15c"}
LINKS = 0x5F5A94


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=0.3, edge=0.2, slot0_rate=0.5)
    mover = case["units"][0]
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 3, 0x0C))
    case["words"] = {k: rng.choice((0, 0x2000, 0x8)) for k in case["words"]}
    case["typewords"] = {t: (rng.choice((0, 1, 0xF, 0xFF)), rng.choice((0, 1, 0xF, 0xFF)), rng.choice((0, 1, 0xF, 0xFF)))
                         for t in sorted(au.UNIT_TYPES)}
    case["typemask"] = {t: rng.choice((0, 1, 8, 0x80, 0xF, 0xF0, 0xFF, 0xFFFF, 0x7)) for t in sorted(au.UNIT_TYPES)}
    case["own_dist"] = rng.choice((0, 1, 2, 3, 4, 5, 6))
    case["own_slot"] = case["nearest"] = rng.choice((0, 1, 2))
    if rng.random() < 0.2:
        case["nearest"] = 3
    case["body"] = rng.choice((0, 1, 2, 3, 4, 5))
    case["map"] = rng.choice((0, 0, 1, 2, 3))
    case["tileflags"] = rng.choice((0, 0, 0x02, 0x40, 0x10, 0x42, 0x80, 0x82))
    case["work"] = 0xFF
    case["mission"] = 0
    case["goto"] = rng.choice(((-1, -1), (0, 0), mover["at"]))
    case["draw"] = rng.randrange(100)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for t in case["typewords"]:
        o.w(au.TYPES + 40 * t + 0x1C, case["typemask"][t], "<H")
    for t, (a, b, c) in case["typewords"].items():
        o.w(au.TYPES + 40 * t + 0x20, a, "<H")
        o.w(au.TYPES + 40 * t + 0x22, b, "<B")
        o.w(au.TYPES + 40 * t + 0x15, c, "<B")
    off = sea.TILE_BASE + sea.stored(*mover["at"]) * 6 + 1
    o.w(off, o.r(off, "<B") | case["tileflags"], "<B")
    o.rand_seq = [case["draw"]]
    assert o.r(LINKS, "<h") == 0
    locals_ = {
        0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0], 0xE4: mover["at"][1],
        0x10C: case["map"], 0xFC: case["body"], 0x38: case["own_dist"], 0x3C: case["own_slot"],
        0x84: case["nearest"],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    base = au.UNITS + 40 * mover["slot"]
    after = (f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x},{o.r(base + 0x14, '<h')},"
             f"{o.r(base + 0x16, '<h')},{o.r(base + 0x20, '<h')}")
    line = " ".join(map(str, [
        f"{case['typemask'][mover['type']]},{case['map']},{case['own_dist']},{case['own_slot']},{case['nearest']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o),
        rc.enc_words(case), ",".join(f"{case['landing'][t]:x}" for t in range(16)), "->", stop, rc.enc_frame(o), after, "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5936)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-settler-maps2.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-settler-maps2-vectors.txt"))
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
        "probe": "tools/ai_settler_maps2_check.py",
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
