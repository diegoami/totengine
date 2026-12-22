#!/usr/bin/env python3
"""The unit AI's type-9 step towards a human's city: `0x50ee31` from `0x515f49` to `0x5161da` (#114).

Entered at `0x515f49` (after the type-9 hunt, `tools/ai_ferry_partisan_check.py`) from a sentinel frame with
the type id `-0x104`, the nearest city `-0x134`, the unit `-0x168`, its civ `-0x180` and its tile
`-0xd0`/`-0xe4`; stops at `0x51b1b1` (a step chosen) or `0x5161da` (the settler section). Nothing is stubbed.

What it does: only for type id 9 with a nearest city (`-0x134 >= 0`) of a human civ the unit's civ has no
treaty bits `6` with. The distance to that city is `-0x6c`; of the eight ring tiles (`0x5d1600`/`0x5d1610`) the
last one that is on the map, holds no unit (`0x57054f`), is landable (`0x57073a`), is no city tile
(`0x57042e`; a city tile ends the scan with no answer), is no further from the city (`0x566dad`) and whose
flag byte (`0x570f15`) has a bit of `0x5c` becomes `-0x160`; the unit's mission byte `+0xe` becomes `0x70`,
the answer `-0xc4` the direction, and the block leaves at `0x51b1b1`.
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
import ai_ring_gate_check as low  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x515F49
STOPS = {0x51B1B1: "51b1b1", 0x5161DA: "5161da"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.05, 0.2)), edge=0.3, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    ring = [t for t in rc.neighbours(mover["at"]) if t in case["terrain"]]
    for _ in range(rng.choice((0, 1, 2))):
        if ring:
            rc.add_unit(case, rng.choice(tids), rng.randrange(8), rng.choice(ring))
    for t in ring:
        if rng.random() < 0.1 and len(case["cities"]) < 6 and t not in {c["at"] for c in case["cities"]}:
            case["cities"].append({"at": t, "owner": rng.randrange(0, 8), "airport": False,
                                   "lifted": False, "flags": 0, "size": 3, "routes": []})
            case["terrain"][t] = 2
    live = len(case["cities"])
    case["type_id"] = rng.choice((9, 9, 9, 9, 3))
    case["city"] = rng.choice([-1, 0, 1 + live] + list(range(1, 1 + live)) * 4)
    if case["city"] >= 1 and rng.random() < 0.7:
        case["humans"] |= 1 << case["cities"][case["city"] - 1]["owner"] if case["city"] <= live else 0
    for a in range(8):
        for b in range(8):
            case["words"][(a, b)] = rng.choice((0, 0, 0x2000, 0x8, 0x4, 0x2, 0x1, 0x10))
    case["flags"] = {t: rng.choice((0, 0x04, 0x08, 0x10, 0x40, 0x20, 0x80, 0x1C, 0x5C)) for t in ring}
    case["orders"] = mover["orders"] = 0xFF
    case["work"] = 0xFF
    case["mission"] = 0
    case["goto"] = (-1, -1)
    low.low_unit(rng, case, case["units"][1:], 0.25)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for t, extra in case["flags"].items():
        off = sea.TILE_BASE + sea.stored(*t) * 6 + 1
        o.w(off, o.r(off, "<B") | extra, "<B")
    locals_ = {
        0x104: case["type_id"], 0x134: case["city"], 0x168: mover["slot"], 0x180: me,
        0xD0: mover["at"][0], 0xE4: mover["at"][1],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    base = au.UNITS + 40 * mover["slot"]
    after = f"0x{o.r(base + 0x0E, '<B'):x}"
    line = " ".join(map(str, [
        f"{case['type_id']},{case['city']},{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), "->", stop, rc.enc_frame(o), after]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5932)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-hunt.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-hunt-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    slot0: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        low.tally(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_ferry_hunt_check.py",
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
