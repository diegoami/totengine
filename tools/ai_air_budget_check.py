#!/usr/bin/env python3
"""The AI air-unit routine `0x50d562`, first block: the flight budget and the nearest own city, `0x50d568`..`0x50d834` (#114).

Entered after the prologue from a frame with the nine arguments (`tools/ai_air_common.py`): the unit, its type, the
pointers to its tile `x`/`y`, the role, the pointer to the mission byte, the own-city distance, the landmass and `-0x158`.
Stops at `0x50d834` (the next block) or the epilogue `0x50ee2c` (answer -1). Nothing is stubbed except the go-home
`0x4a3a6f` (logged `home:unit`); the allowance `0x568da2`, the moves left `0x568f99` and the distance `0x566c40` run natively.

What it does: the fuel byte of the type (`0x5f470b`) is 0 for a unit that does not need fuel: its budget `-0x10` is twice
the allowance; else `(fuel - (unit byte +0xf + 1)) * allowance + moves left`; the budget is divided by the move unit
`0x5f5eb8`. The nearest own city (live, on the active map, owned by the unit's civ) by `0x566c40` from `(*x, *y)` is
`-0x30` (-1 for none) and its distance `-0x48` (9999 start). With fuel 1 a unit without go-to orders whose allowance
halved is at least its moves left and whose city distance equals the budget gets mission `0x48` and goes home (answer -1);
with another fuel the same for `fuel / 2 <= unit byte +0xf` and a city distance within the budget.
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

ENTRY = 0x50D568
STOPS = {0x50D834: "50d834", ac.EPILOGUE: "50ee2c"}
MOVE_UNIT = 0x5F5EB8


class Original(ac.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.1, 0.3)), edge=0.2, slot0_rate=0.5)
    mover = case["units"][0]
    if rng.random() < 0.2:
        mover["owner"] = 0  # civ 0 owns the dead city slot 0 too: its live flag must be tested
    case["fuel"] = {t: rng.choice((0, 0, 1, 1, 2, 3, 4, 5, 6, 8, -1, 127)) for t in sorted(au.UNIT_TYPES)}
    case["work"] = rng.choice((0xFF, 0, 0, 1, 2, 3, 5, 8))
    case["move_unit"] = rng.choice((1, 2, 3, 3, 4, 6))
    mover["spent"] = rng.choice((0, 0, 1, 2, 3, 6, 9, 20))
    mover["damage"] = rng.choice((0, 0, 0, 3, 6))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0x0C, 0x0C, 3))
    case["mission"] = rng.choice((0, 0x33))
    tiles = list(sea.tiles_on_map())
    case["at"] = mover["at"] if rng.random() < 0.7 else rng.choice(tiles)
    case["role"] = rng.choice((0, 1, 4, 7))
    case["own_dist"] = rng.choice((0, 1, 2, 5))
    case["landmass"] = rng.choice((0, 1, 2, 3))
    case["f158"] = rng.choice((0, 1))
    return case


def tune(o, case, rng):
    """A fuel-1 unit whose moves left are exactly half its allowance, with an own city exactly a budget away."""
    mover = case["units"][0]
    me = mover["owner"]
    case["fuel"][mover["type"]] = 1
    case["work"] = 0
    case["orders"] = mover["orders"] = 0xFF
    rc.run_setup(o, case)
    half = o.call(0x568DA2, mover["slot"]) >> 1
    for spent in range(0, 60):
        mover["spent"] = spent
        rc.run_setup(o, case)
        if o.call(0x568F99, mover["slot"]) == half:
            break
    rc.run_setup(o, case)
    budget = o.call(0x568F99, mover["slot"]) // case["move_unit"]
    x0, y0 = case["at"]
    spots = [t for t in sea.tiles_on_map()
             if ((min(abs(t[0] - x0), 20 - abs(t[0] - x0)) + abs(t[1] - y0)) >> 1) == budget + rng.choice((0, 0, 0, 1, -1))
             and t not in {c["at"] for c in case["cities"]}]
    if spots:
        case["cities"][0]["at"] = rng.choice(spots)
        case["cities"][0]["owner"] = me


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for t, v in case["fuel"].items():
        o.w(au.TYPES + 40 * t + 0x0B, v, "<b")
    o.w(MOVE_UNIT, case["move_unit"], "<B")
    o.w(ac.X, case["at"][0], "<i")
    o.w(ac.Y, case["at"][1], "<i")
    o.w(ac.MISSION, case["mission"], "<B")
    args = [mover["slot"], mover["type"], ac.X, ac.Y, case["role"], ac.MISSION, case["own_dist"], case["landmass"],
            case["f158"]]
    # The allowance `0x568da2` and the moves left `0x568f99` are pure reads of the unit: asked first, recorded.
    allowance = o.call(0x568DA2, mover["slot"])
    moves_left = o.call(0x568F99, mover["slot"])
    positions = rc.stack_positions(o, case)
    # With fuel 1 and no go-to orders, a spent unit passes the gates before the distance test: also a wanted case.
    case["near_gate"] = (case["fuel"][mover["type"]] == 1 and case["orders"] != 0x0C
                         and (allowance >> 1) >= moves_left and (allowance >> 1) - moves_left <= 1)
    stop = o.run_air(args, {})
    base = au.UNITS + 40 * mover["slot"]
    after = f"0x{o.r(base + 0x0E, '<B'):x},0x{o.r(base + 0x11, '<B'):x}"
    answer = o.answer if stop == "50ee2c" else "-"
    line = " ".join(map(str, [
        f"{mover['type']},{case['fuel'][mover['type']]},0x{case['work']:x},{case['move_unit']},{case['at'][0]},{case['at'][1]},"
        f"{allowance},{moves_left}",
        rc.enc_cities(case), rc.enc_units(case, positions), f"0x{case['orders']:x}", "->", stop, answer,
        rc.enc_frame(o), after, "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5950)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-air-budget.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-air-budget-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    lines = []
    for n in range(args.count):
        # A third of the cases are drawn again (up to 40 times) until the city distance equals the budget
        # exactly (the unit goes home, or would with other orders): that path needs the equality.
        for _ in range(40 if n % 3 == 0 else 1):
            case = random_case(rng)
            if n % 5 == 1:
                tune(o, case, rng)
            line, stop = run_case(o, case)
            if stop == "50ee2c" or (0x48 in o.writes and o.writes.get(0x48) == o.writes.get(0x10)) or case["near_gate"]:
                break
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_air_budget_check.py",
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
