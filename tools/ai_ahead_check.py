#!/usr/bin/env python3
"""The unit AI's direction loop, lookahead terms: `0x50ee31` from `0x51a820` to `0x51aade` (#114).

Entered at `0x51a820` (the landing and airbase terms are done, `tools/ai_shore_check.py`) from a sentinel frame with the direction index `-0x5c`, the score `-0x14`,
`-0x64`, `-0x144`, `-0x154` and the unit's tile; stops at `0x51aade` (the best-direction update follows, `tools/ai_pick_check.py`). Every callee runs natively.

What it does: with `-0x64` set it looks four steps ahead in direction `-0x5c` (`-0x124`/`-0x138`): a tile on the map that the civ has not seen (`0x5702cd`) and the unit's type may
stand on (`0x57073a`) adds 8 for land and 2 for ocean. It then looks at the eight neighbours of that tile: each on the map and landable adds 2 when the civ has not seen it (and
it is land or the unit is a sea unit) and takes 2 off when a unit holds it (`0x57054f`); a unit with `-0x154` adds the terrain's `0x5d11f2` byte of every such tile (twice
in a game with `0x607652` at least 1 and the word `0x6031bc` set).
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

ENTRY = 0x51A820
STOPS = {0x51AADE: "51aade"}


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.2, 0.5)), edge=0.5, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    tiles = list(sea.tiles_on_map())
    for _ in range(rng.choice((0, 2, 5, 9))):
        spot = rng.choice(tiles)
        if spot != mover["at"] and spot not in {c["at"] for c in case["cities"]}:
            rc.add_unit(case, rng.choice(tids), rng.randrange(8), spot)
    case["i"] = rng.randrange(0, 8)
    case["f64"] = rng.choice((0, 1, 1, 1))
    case["f144"] = rng.choice((0, 1, 2, 2))
    case["f154"] = rng.choice((0, 1))
    case["score"] = rng.randrange(-20, 30)
    case["vis"] = rng.choice((0.2, 0.5, 0.8))
    case["t2"] = [rng.choice((0, 1, 2, -1, 3, -3, 5)) for _ in range(16)]
    case["b652"] = rng.choice((0, 1, 2))
    case["w31bc"] = rng.choice((0, 1, 7))
    case["work"] = 0xFF
    case["orders"] = mover["orders"] = 0xFF
    return case


def run_case(o, case, rng):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for c in case["cities"]:
        # The city lookup `0x57042e` needs an owner nibble on the city tile.
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    for t in sea.tiles_on_map():
        # What each civ has seen of the tile (record byte +4).
        bits = 0
        for civ in range(8):
            if rng.random() < case["vis"]:
                bits |= 1 << civ
        o.w(sea.TILE_BASE + sea.stored(*t) * 6 + 4, bits, "<B")
    for k in range(16):
        # The terrain table's third byte (the game's is flat in this harness): a value of every terrain.
        o.w(0x5D11F2 + 24 * k, case["t2"][k] & 0xFF, "<B")
    o.w(0x607652, case["b652"], "<B")
    o.w(0x6031BC, case["w31bc"], "<H")
    vis = ",".join(f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 4, '<B'):02x}" for t in sea.tiles_on_map())
    terr = ",".join(f"{o.r(0x5D11F2 + 24 * k, '<b') & 0xFF:x}" for k in range(16))
    locals_ = {0x5C: case["i"], 0x14: case["score"], 0x64: case["f64"], 0x144: case["f144"], 0x154: case["f154"],
               0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0], 0xE4: mover["at"][1]}
    positions = rc.stack_positions(o, case)
    stop = o.run_part(locals_)
    hd = (f"{case['i']},{case['f64']},{case['f144']},{case['f154']},{case['score']},{case['b652']},{case['w31bc']},"
          f"{case['humans']}")
    line = " ".join(map(str, [
        hd, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), vis, terr, rc.enc_types(case), "->", stop,
        rc.enc_frame(o)]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5986)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-ahead.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-ahead-vectors.txt"))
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
        line, stop = run_case(o, case, rng)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_ahead_check.py",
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
