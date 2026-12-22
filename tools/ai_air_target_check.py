#!/usr/bin/env python3
"""The AI air-unit routine `0x50d562`, target search: `0x50d834` to `0x50dbca` (#114).

Entered at `0x50d834` (after the flight budget, `tools/ai_air_budget_check.py`) from a frame with the nine arguments and the
locals the block reads: the unit's civ `-0x58` and the budget `-0x10`; stops at `0x50dbca` (the search is done, the best
target is `-0x54`), at `0x50dec5` (the gates `0x5f4705 & 0x10` and the type argument's byte `0x5f470c < 0x63` failed)
or at `0x50ee2c` (never here). Everything runs natively; the stack counter `0x56b64b`, the tile helpers `0x57054f`,
`0x570f15`, `0x5704a5`, `0x57042e`, `0x57012c` and the distance `0x566c40` over the harness world, whose type table
bytes (`+5`, `+9`, `+0xc`, `+0x10`, `+0x11`) are random.

What it does: a unit whose type has flag `0x10` and whose type argument's byte `+0xc` is below `0x63` walks the unit table for
the best enemy to strike: live units on the active map owned by another civ at war with it (treaty word bit `0x2000`),
of a type whose byte `+9` is not 1, on the map, within the unit's allowance (`0x568da2` over the move unit `0x5f5eb8`) of
`(*x, *y)`. A target's worth `-4` is its type's byte `+0x10`; on a tile with a fortress (flag bits `0x42 == 0x40`) or an owned
fortress city (`0x5704a5`) it doubles when the tile's stack counts 1 (`0x56b64b(u, 2)`) and again for a neighbour tile held
by the unit's own civ; on a tile without a city it is the stack's cost sum (`0x56b64b(u, 0)`); it doubles again on an ocean
tile and on a fortress tile, and the type's byte `+0x11` is added. The best (last on a tie: `>=`) is `-0x54` with its worth in `-0xc`.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_air_common as ac  # noqa: E402
import ai_ring_common as rc  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRY = 0x50D834
STOPS = {0x50DBCA: "50dbca", 0x50DEC5: "50dec5", ac.EPILOGUE: "50ee2c"}
MOVE_UNIT = 0x5F5EB8


class Original(ac.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    tids = sorted(au.UNIT_TYPES)
    tiles = list(sea.tiles_on_map())
    # Type table bytes: flags (+5), kind (+9), the argument gate (+0xc), worth (+0x10) and bonus (+0x11).
    case["tb"] = {t: (rng.choice((0x10, 0x10, 0x30, 0x00, 0x11)), rng.choice((0, 1, 2, 3)),
                      rng.choice((0, 5, 50, 98, 99, 100, 120, -1)), rng.choice((0, 1, 2, 3, 5, 8, 30)),
                      rng.choice((0, 0, 1, 2, -1))) for t in tids}
    case["move_unit"] = rng.choice((1, 2, 3))
    mover["spent"] = rng.choice((0, 0, 1, 3))
    case["type_arg"] = rng.choice(tids)
    case["at"] = mover["at"] if rng.random() < 0.7 else rng.choice(tiles)
    case["f58"] = me if rng.random() < 0.95 else rng.randrange(8)
    case["budget"] = rng.choice((0, 3, 10, 30))
    for t in tiles:
        if rng.random() < 0.1:
            case["terrain"][t] = au.OCEAN
    near = [t for t in tiles if abs(t[0] - case["at"][0]) <= 4 and abs(t[1] - case["at"][1]) <= 3]
    for _ in range(rng.choice((0, 2, 4, 6, 8))):
        spot = rng.choice(near + [c["at"] for c in case["cities"]] * 2)
        owner = rng.choice((me, rng.randrange(8), rng.randrange(8)))
        for _ in range(rng.choice((1, 1, 2, 3))):
            rc.add_unit(case, rng.choice(tids), owner, spot, cap=au.SLOTS - 2)
    for c in case["cities"]:
        if rng.random() < 0.4:
            c["owner"] = 0  # an airbase of civ 0 is the one tile the stack's cost sum is taken on
    case["flags"] = {t: rng.choice((0, 0x40, 0x42, 0x02, 0x04, 0x40)) for t in near if rng.random() < 0.3}
    for c in case["cities"]:
        if rng.random() < 0.6:
            case["flags"][c["at"]] = 0x40
    case["words"] = {k: rng.choice((0, 0x2000, 0x2000, 0x2008, 0x8)) for k in case["words"]}
    case["orders"] = mover["orders"] = 0xFF
    case["mission"] = 0
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    for c in case["cities"]:
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    for t, bits in case["flags"].items():
        off = sea.TILE_BASE + sea.stored(*t) * 6 + 1
        o.w(off, o.r(off, "<B") | bits, "<B")
    for t, (flags, kind, gate, worth, bonus) in case["tb"].items():
        base = au.TYPES + 40 * t
        o.w(base + 5, flags, "<B")
        o.w(base + 9, kind, "<b")
        o.w(base + 0x0C, gate, "<b")
        o.w(base + 0x10, worth, "<b")
        o.w(base + 0x11, bonus, "<b")
    o.w(MOVE_UNIT, case["move_unit"], "<B")
    o.w(ac.X, case["at"][0], "<i")
    o.w(ac.Y, case["at"][1], "<i")
    args = [mover["slot"], case["type_arg"], ac.X, ac.Y, 0, ac.MISSION, 0, 0, 0]
    allowance = o.call(0x568DA2, mover["slot"])
    positions = rc.stack_positions(o, case)
    stop = o.run_air(args, {0x58: case["f58"], 0x10: case["budget"]})
    tb = "+".join(f"{t}:{v[0]:x}:{v[1]}:{v[2]}:{v[3]}:{v[4]}" for t, v in sorted(case["tb"].items()))
    line = " ".join(map(str, [
        f"{mover['type']},{case['type_arg']},{case['f58']},{case['budget']},{case['move_unit']},{case['at'][0]},{case['at'][1]},"
        f"{allowance},{case['humans']}",
        rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case), tb, "->", stop,
        rc.enc_frame(o)]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5951)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-air-target.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-air-target-vectors.txt"))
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
        "probe": "tools/ai_air_target_check.py",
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
