#!/usr/bin/env python3
"""The unit AI's type-9 (Partisans) hunt: `0x50ee31` from `0x515d07` to `0x515f49` (#114).

Entered at `0x515d07` (after the second pillage block) from a sentinel frame with the unit's type id
`-0x104`, the unit `-0x168`, its civ `-0x180`, its tile `-0xd0`/`-0xe4`, the landmass-like value `-0xfc`
and the found flag `-0xa0`; stops at `0x51b1b6` (a target found) or `0x515f49` (the next block). Nothing is
stubbed: `0x566c40`, `0x5701d1` and `0x505b1f` run natively.

What it does: only for type id 9. The unit table is walked over the word `0x607666` (reusing `-0x168`, restored
after, the unit saved in `-0x94`): live units of the active map whose type role (`0x5f4712`) is at least 5,
whose owner is another civ without the treaty bits `6` towards it, within 3 (`0x566c40`, the wrapped
Manhattan distance halved), seen by the unit's civ (byte `+0xb` bit) and on the landmass `-0xfc`
(`0x5701d1`): the first gives the unit `0x505b1f(unit, 0x50, x, y)` and sets `-0xa0`, which leaves at
`0x51b1b6`.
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

ENTRY = 0x515D07
STOPS = {0x51B1B6: "51b1b6", 0x515F49: "515f49"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.3, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    spots = [t for t in sea.tiles_on_map() if t != mover["at"]]
    near = [t for t in spots if abs(t[0] - mover["at"][0]) + abs(t[1] - mover["at"][1]) <= 10]
    for _ in range(rng.choice((0, 1, 2, 4, 6))):
        rc.add_unit(case, rng.choice(tids), rng.choice((me, rng.randrange(8), rng.randrange(1, 8))),
                    rng.choice(near or spots))
    for t in set(case["roles"]):
        case["roles"][t] = rng.choice((0, 3, 4, 5, 5, 6, 7, 9))
    case["type_id"] = rng.choice((9, 9, 9, 9, 3))
    case["found"] = rng.choice((0, 0, 0, 1))
    low.low_unit(rng, case, case["units"][1:], 0.25)
    case["visible"] = {u["slot"]: rng.choice((0xFF, 0x00, 1 << me, rng.randrange(256))) for u in case["units"]}
    for a in range(8):
        for b in range(8):
            case["words"][(a, b)] = rng.choice((0, 0, 0x2000, 0x8, 0x4, 0x2, 0x6, 0x10, 0x20, 0x1, 0x1, 0x9, 0x2001))
    case["other_map"] = [u["slot"] for u in case["units"][1:] if rng.random() < 0.1]
    case["dead"] = [u["slot"] for u in case["units"][1:] if rng.random() < 0.1]
    # The landmass value: that of a random unit's tile, or any.
    pool = [case["landmass_map"][u["at"]] for u in case["units"]] + [0, 3, 17]
    case["landmass"] = rng.choice(pool)
    case["orders"] = mover["orders"] = 0xFF
    case["work"] = 0xFF
    case["mission"] = 0
    case["goto"] = (-1, -1)
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for u in case["units"]:
        base = au.UNITS + 40 * u["slot"]
        o.w(base + 0x0B, case["visible"][u["slot"]], "<B")
        if u["slot"] in case["other_map"]:
            o.w(base + 4, 1, "<h")
        if u["slot"] in case["dead"]:
            o.w(base + 0x1E, 0, "<I")
    locals_ = {
        0x104: case["type_id"], 0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0],
        0xE4: mover["at"][1], 0xFC: case["landmass"], 0xA0: case["found"],
    }
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    base = au.UNITS + 40 * mover["slot"]
    after = (f"0x{o.r(base + 0x11, '<B'):x},0x{o.r(base + 0x0E, '<B'):x},"
             f"{o.r(base + 0x14, '<h')},{o.r(base + 0x16, '<h')}")
    vis = ",".join(f"{case['visible'][u['slot']]:x}" for u in case["units"])
    line = " ".join(map(str, [
        f"{case['type_id']},{case['landmass']},{case['found']},{case['humans']}",
        "/".join(map(str, case["dead"])) or "-", "/".join(map(str, case["other_map"])) or "-", vis,
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case),
        rc.enc_types(case), "->", stop, rc.enc_frame(o), after, "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5931)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ferry-partisan.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ferry-partisan-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    slot0: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        low.tally(slot0, {**case, "dead_units": case["dead"] + case["other_map"]})
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_ferry_partisan_check.py",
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
