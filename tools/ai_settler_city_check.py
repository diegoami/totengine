#!/usr/bin/env python3
"""The unit AI's settler section, role-0x15 block: `0x50ee31` from `0x517c24` to `0x518349` (#114).

Entered at `0x517c24` (after the work-site block, `tools/ai_settler_site2_check.py`) from a sentinel frame with the
locals it reads: the role `-0xe0`, `-0x128`, `-0xb0`, `-0x158`, the own-city distance `-0x38` and slot `-0x3c`,
the unit's terrain `-0x7c` and landmass `-0xfc`, the unit `-0x168`, its civ `-0x180` and its tile
`-0xd0`/`-0xe4`; stops at `0x518349` (the next section) or an exit `0x51b120`, `0x51b11b`, `0x51b116`, `0x51b111`,
`0x51b10c`, `0x51b107`, `0x51b102`, `0x51b0fd`, `0x51b0f8`, `0x51b0f3`, `0x51b0ee`. The go-to `0x505b1f` runs
natively and is logged (`goto:unit:mission:x:y`); every other callee runs natively over the world of
`tools/ai_settler_dest_check.py` (terrain table, advances, flag bytes, rivers).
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

ENTRY = 0x517C24
EXITS = (0x51B120, 0x51B11B, 0x51B116, 0x51B111, 0x51B10C, 0x51B107, 0x51B102, 0x51B0FD, 0x51B0F8, 0x51B0F3, 0x51B0EE)
STOPS = {0x518349: "518349", **{a: f"{a:x}" for a in EXITS}}


RADIUS = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2), (2, -2), (2, 2), (-2, 2), (-2, -2),
          (1, -3), (3, -1), (3, 1), (1, 3), (-1, 3), (-3, 1), (-3, -1), (-1, -3))


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS


def random_case(rng):
    case = sd.random_case(rng)
    mover = case["units"][0]
    here = mover["at"]
    tiles = list(sea.tiles_on_map())
    case["role"] = rng.choice((0x15, 0x15, 0x15, 0x15, 5))
    case["f128"] = rng.choice((0, 0, 0, 0, 1))
    case["b0"] = rng.choice((0, 0, 0, 0, 1))
    case["f158"] = rng.choice((0, 1, 1))
    case["own_dist"] = rng.choice((0, 1, 2, 2, 3, 4))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0x0C, 3))
    # The home city (the unit's `+0x12` byte): sometimes none, sometimes a city, sometimes off the table.
    live = len(case["cities"])
    mover["home"] = rng.choice((0xFF, 0xFF, 0, 1, rng.randrange(1, 1 + live), live + 1, 0x80, 0xFE))
    case["landmass"] = rng.choice((1, 2, 3, 4, 5, 6))
    if rng.random() < 0.5 and mover["home"] != 0xFF and 1 <= mover["home"] <= live:
        case["landmass"] = case["landmass_map"][case["cities"][mover["home"] - 1]["at"]]
    if rng.random() < 0.75:
        # Every gate open: a land tile, own distance 1..2, the home city none and close, work around the city.
        case["role"], case["f128"], case["b0"], case["f158"] = 0x15, 0, 0, rng.choice((0, 0, 1))
        case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 3))
        case["own_dist"] = rng.choice((1, 2, 2, 3, 4))
        mover["home"] = 0xFF
        case["terrain"][here] = rng.choice((0, 2, 2, 4))
        index = rng.randrange(live)
        taken = {c["at"] for c in case["cities"]}
        spots = [(here[0] + dx, here[1] + dy) for dx, dy in rc.RING_OFFSETS if (here[0] + dx, here[1] + dy) in case["terrain"]
                 and (here[0] + dx, here[1] + dy) not in taken and (here[0] + dx, here[1] + dy) != here]
        if spots:
            case["cities"][index]["at"] = rng.choice(spots)
            case["terrain"][case["cities"][index]["at"]] = rng.choice((0, 2, 2, 4))
        case["own_slot"] = 1 + index
        if rng.random() < 0.15:
            case["own_slot"] = rng.choice((0, -1))
        if live > 1 and rng.random() < 0.3 and spots:
            # The home city is another city near the unit, on the same landmass.
            other = rng.choice([i for i in range(live) if i != index])
            where = [t for t in spots if t not in {c["at"] for c in case["cities"]}]
            if where:
                case["cities"][other]["at"] = rng.choice(where)
                case["terrain"][case["cities"][other]["at"]] = rng.choice((0, 2, 2, 4))
                case["landmass_map"][case["cities"][other]["at"]] = case["landmass_map"][case["cities"][index]["at"]]
                mover["home"] = 1 + other
        case["flags"][here] = rng.choice((0, 0x10, 0x10, 0x14, 0x30, 0x04, 0x08, 0x20, 0x80, 0x82))
        if rng.random() < 0.08 and 0 <= case["f7c"] < len(case["table"]):
            # Irrigation turns but no mining turns (`+0xc` set, `+0xd` zero) on the unit's own tile.
            case["table"][case["f7c"]][4] = rng.choice((1, 5, 10))
            case["table"][case["f7c"]][5] = 0
            case["flags"][here] = 0x30
            case["f158"], case["own_dist"] = 0, rng.choice((1, 2))
        case["landmass"] = case["landmass_map"][case["cities"][index]["at"]]
        for t in tiles:
            if abs(t[0] - case["cities"][index]["at"][0]) <= 3 and abs(t[1] - case["cities"][index]["at"][1]) <= 3:
                if t not in taken and rng.random() < 0.7:
                    case["flags"][t] = rng.choice((0, 0, 0x04, 0x08, 0x10, 0x14, 0x20, 0x30, 0x80, 0x82, 0xC0, 0x02))
                    case["terrain"][t] = rng.choice((0, 2, 2, 4, 5, au.OCEAN)) if rng.random() < 0.8 else case["terrain"].get(t, 2)
        if rng.random() < 0.12:
            # The whole radius is sea, except (sometimes) one of the last tiles: the scan's end is tested.
            cx, cy = case["cities"][index]["at"]
            # ... and the unit's own tile passes the checks before the scan (rail there, no work on its terrain).
            case["f158"], case["own_dist"] = 0, rng.choice((1, 2))
            case["flags"][here] = 0x30
            case["advanced"][mover["type"]] = 0  # the sea is not landable for this type
            case["landing"][au.OCEAN] = 0xFE
            if 0 <= case["f7c"] < len(case["table"]):
                case["table"][case["f7c"]][4] = case["table"][case["f7c"]][5] = 0
            ring = [((cx + dx) % 20, cy + dy) for dx, dy in RADIUS]
            for t in ring:
                if t in case["terrain"] and t not in taken and t != here:
                    case["terrain"][t] = au.OCEAN
                    case["flags"].pop(t, None)
            if rng.random() < 0.7:
                last = ring[rng.choice((16, 17, 18, 19))]
                if last in case["terrain"] and last not in taken and last != here:
                    case["terrain"][last] = rng.choice((0, 2, 4))
                    case["flags"][last] = rng.choice((0, 0x10, 0x04, 0x30))
    elif rng.random() < 0.5:
        # A settler near its home city: a city within the 20-tile radius, land around it.
        c = case["cities"][rng.randrange(live)]
        for t in tiles:
            if abs(t[0] - c["at"][0]) <= 3 and abs(t[1] - c["at"][1]) <= 3 and t != here:
                case["terrain"][t] = rng.choice((0, 2, 2, 4, au.OCEAN)) if rng.random() < 0.7 else case["terrain"].get(t, 2)
        case["own_slot"] = 1 + case["cities"].index(c)
    return case


def run_case(o, case):
    mover = case["units"][0]
    return sd.run_case(o, case, {0xE0: case["role"], 0x128: case["f128"], 0xB0: case["b0"], 0x158: case["f158"],
                                 0xFC: case["landmass"]},
                       extra=(f"{case['role']},{case['f128']},{case['b0']},{case['f158']},{case['landmass']}",),
                       with_log=True)


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5944)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-settler-city.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-settler-city-vectors.txt"))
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
        "probe": "tools/ai_settler_city_check.py",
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
