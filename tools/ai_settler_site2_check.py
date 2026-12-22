#!/usr/bin/env python3
"""The unit AI's settler section, work-site block: `0x50ee31` from `0x5177f4` to `0x517c24` (#114).

Entered at `0x5177f4` (after the terrain-work orders block, `tools/ai_settler_dest_check.py`) from a sentinel
frame with the locals it reads: `-0xf0`, the unit `-0x168`, its civ `-0x180`, its tile `-0xd0`/`-0xe4` and map
`-0x10c`, the own-city distance `-0x38` and slot `-0x3c`, the unit's terrain `-0x7c` and landmass `-0xfc`; stops at
`0x517c24` (the role-0x15 block) or an exit `0x51b134`, `0x51b12f`, `0x51b12a`, `0x51b125`. Nothing is stubbed:
`0x56b0d3`, `0x56b64b`, `0x5691ed`, `0x56b92f`, `0x56cf7a`, `0x5707a6`, `0x566dad`, `0x49c820` and the tile
helpers run natively over the harness world; the civ's word `0x5f68ae`, the 60-byte table at `0x606f49`, the
landmass words `0x61bcaa`, the city counts `0x5f6e70`, the rotation word `0x607648`, the terrain table, the civ
byte, the advances, the resource seed and the unit flag word are random.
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

ENTRY = 0x5177F4
STOPS = {0x517C24: "517c24", 0x51B134: "51b134", 0x51B12F: "51b12f", 0x51B12A: "51b12a", 0x51B125: "51b125"}
CIV_WORD, CITY_TABLE, LANDMASS_WORDS, COUNTS, ROTATION = 0x5F68AE, 0x606F49, 0x61BCAA, 0x5F6E70, 0x607648


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = sd.random_case(rng)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    case["f0"] = rng.choice((0, 1, 2, 2))
    case["own_dist"] = rng.choice((0, 1, 1, 1, 2, 3))
    case["uflags"] = rng.choice((0, 0, 0x200, 0x8000, 0x8200, 0x80, 0x08))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0x0C, 0x0C, 3))
    case["landmass"] = rng.choice((0, 1, 2, 3, 4, 5))
    case["civ_word"] = rng.choice((0, 1, 2, 3, 5))
    case["city_table"] = {w: rng.choice((0, 1, 2, 5, 20, 127, -1, -30)) for w in range(6)}
    case["lm_words"] = [rng.choice((0, 1, 2, 3, 5, 20, 100)) for _ in range(6)]
    case["counts"] = [[rng.choice((0, 0, 1, 2, 3, 5, 9, 40)) for _ in range(6)] for _ in range(8)]
    case["rotation"] = rng.choice((0, 1, 2, 3, 5, 7, 9, 15, 0xFFFF))
    if rng.random() < 0.3:
        # The "enough settlers on this landmass" test: go-to orders, flag bit 0x200 clear, big words.
        case["orders"] = mover["orders"] = 0x0C
        case["uflags"] &= ~0x200
        case["city_table"] = {w: rng.choice((0, 1, 3, 5, 9)) for w in range(6)}
        case["lm_words"] = [rng.choice((1, 3, 10, 50, 100)) for _ in range(6)]
        case["counts"] = [[rng.choice((0, 1, 2, 5, 9, 40)) for _ in range(6)] for _ in range(8)]
        case["f0"] = rng.choice((0, 1))
    if rng.random() < 0.7:
        # A site worth taking: ring tiles on land with no unit, a city of ours close, work to do.
        case["f0"] = rng.choice((0, 1))
        case["uflags"] &= ~0x200
        case["own_dist"] = rng.choice((0, 1, 1))
        ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
        for t in ring:
            if rng.random() < 0.6:
                case["terrain"][t] = rng.choice((0, 2, 2, 4))
        for t in ring:
            case["flags"].setdefault(t, rng.choice((0, 0, 0x04, 0x10)))
    if rng.random() < 0.04:
        lone_ring_city(rng, case)
    return case


def lone_ring_city(rng, case):
    """One ring tile holds a city (often civ 0's) and no other ring tile is landable: the walk's city skip
    then shows in the frame, where no later tile overwrites the stack head `-0x50`."""
    mover = case["units"][0]
    here = mover["at"]
    taken = {c["at"] for c in case["cities"]}
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    spots = [t for t in ring if t not in taken]
    if not spots:
        return
    spot = rng.choice(spots)
    case["f0"], case["own_dist"] = 0, 1
    case["orders"] = mover["orders"] = 0xFF
    case["advanced"][mover["type"]] = 0  # the sea is not landable for this type
    case["landing"][au.OCEAN] = 0xFE
    for t in ring:
        case["terrain"][t] = au.OCEAN
    case["terrain"][spot] = 2
    case["cities"].append({"at": spot, "owner": rng.choice((0, 0, mover["owner"])), "airport": False,
                           "lifted": False, "flags": 0, "size": 3, "routes": []})


def run_case(o, case):
    def setup(o):
        for civ in range(8):
            o.w(CIV_WORD + rc.STRIDE * civ, case["civ_word"], "<h")
        for w, v in case["city_table"].items():
            o.w(CITY_TABLE + 60 * w, v, "<b")
        for lm, v in enumerate(case["lm_words"]):
            o.w(LANDMASS_WORDS + 40 * lm, v, "<h")
        for civ, row in enumerate(case["counts"]):
            for lm, v in enumerate(row):
                o.w(COUNTS + rc.STRIDE * civ + lm, v, "<B")
        o.w(ROTATION, case["rotation"], "<H")

    return sd.run_case(o, case, {0xFC: case["landmass"]}, extra=(
        f"{case['landmass']},{case['civ_word']},{case['rotation']}",
        ",".join(f"{case['city_table'][w] & 0xFF:x}" for w in range(6)),
        ",".join(f"{v:x}" for v in case["lm_words"]),
        "/".join(",".join(f"{v:x}" for v in row) for row in case["counts"])), setup=setup)


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5943)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-settler-site2.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-settler-site2-vectors.txt"))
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
        "probe": "tools/ai_settler_site2_check.py",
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
