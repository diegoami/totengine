#!/usr/bin/env python3
"""The AI's "go to the coast next to a target" routine `0x505b6f` and its goto orders `0x505b1f` (#560, #561, #114).

Executes the unpatched civ2.bak routine `0x505b6f(unit, arg, x, y)` under Unicorn on the harness and 20x20 wrapping
map of tools/pillage_check.py, with everything it calls: for a ship whose target tile `(x, y)` is on land, it takes the first of the
twenty tiles of the table `0x5d1620`/`0x5d1650` around the target that is on the map, **ocean**, one the unit's type may stand on
(`0x57073a`), on the unit's own landmass and has a land neighbour of the target's landmass that is no city and not "-2" in the
landing table; that tile replaces the target. Then `0x505b1f(unit, arg, x, y)` gives the unit go-to orders: orders `0xc`, byte
`+0xe` = arg, destination words `+0x14`/`+0x16`. Tiles get random landmass numbers (land 1 or 3, ocean 2 or 4), owner nibbles and
terrain; the landing table holds -2 for ocean. The vectors hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import pillage_check as pc  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_ai_prologue_check as ua  # noqa: E402

ROUTINE = 0x505B6F
LANDING = 0x66F8C6


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    case["units"] = [mover]
    case["placement"] = [mover["slot"]]
    if not mover["owner"]:
        mover["owner"] = rng.randrange(1, 8)
    # The sea around the unit, land around the target, land and sea numbered at random.
    tiles = list(sea.tiles_on_map())
    interior = [t for t in tiles if 3 <= t[0] <= 16 and 3 <= t[1] <= 16]
    target = rng.choice(tiles) if rng.random() < 0.5 else rng.choice(interior)
    mover["at"] = rng.choice([t for t in interior if abs(t[0] - target[0]) + abs(t[1] - target[1]) >= 2] or interior)
    case["target"] = target
    case["cities"] = [c for c in case["cities"] if c["at"] not in (target, mover["at"])]
    sea_share = rng.choice((0.3, 0.5, 0.7))
    case["landmass"] = {}
    for t in tiles:
        ocean = rng.random() < sea_share
        case["terrain"][t] = au.OCEAN if ocean else 2
        case["landmass"][t] = rng.choice((2, 2, 2, 4)) if ocean else rng.choice((1, 1, 1, 3, 0))
    case["terrain"][mover["at"]] = au.OCEAN
    case["landmass"][mover["at"]] = rng.choice((2, 2, 2, 4))
    case["terrain"][target] = 2
    case["landmass"][target] = rng.choice((1, 1, 3, 0))
    # Some cities on land near the target.
    near = [t for t in ap.near(rng, target, 3) if t in case["terrain"] and case["terrain"][t] != au.OCEAN and t != mover["at"]]
    for t in rng.sample(near, k=min(len(near), rng.choice((0, 1, 2, 4, 8, 12)))):
        case["cities"].append({"at": t, "owner": rng.choice((0, 0, 1, 2, 3, 4, 5, 6, 7)), "airport": False, "lifted": False})
    case["slot0"] = 0
    case["arg"] = rng.choice((0, 1, 100, 255))
    mover["type"] = rng.choice(au.SHIPS + au.LAND[:2] + au.AIR[:1])
    return case


rng_adv = random.Random(505)


def run_case(o, case):
    pc.setup(o, case)
    mover = case["units"][0]
    for t in sea.tiles_on_map():
        base = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(base + 3, case["landmass"][t], "<B")
    for terrain in range(16):
        o.w(LANDING + 24 * terrain, -2 if terrain == 10 else 0, "<b")
    case["advanced"] = {}
    for typ in sorted(au.UNIT_TYPES):
        flag = rng_adv.choice((0, 0x10, 0x10, 0x20))
        o.w(au.TYPES + 40 * typ + 0x24, flag, "<B")
        case["advanced"][typ] = flag
    base = au.UNITS + 40 * mover["slot"]
    o.w(base + 9, mover["owner"], "<B")
    o.w(base + 0x11, 0xFF, "<B")
    o.call(ROUTINE, mover["slot"], case["arg"], *case["target"])
    after = (o.r(base + 0x11, "<B"), o.r(base + 0x0E, "<B"), o.r(base + 0x14, "<h"), o.r(base + 0x16, "<h"))
    return encode(case, after, o), after


def encode(case, after, o):
    mover = case["units"][0]
    j = ua.j
    cities = j(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"])
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}{case['landmass'][t]:x}"
        for t in sea.tiles_on_map())
    advanced = j(f"{t},{f}" for t, f in sorted(case["advanced"].items()))
    return " ".join(map(str, [
        advanced, mover["slot"], f"{mover['slot']},{mover['type']},{mover['owner']},{mover['at'][0]},{mover['at'][1]}", cities,
        tiles, case["slot0"], f"{case['arg']},{case['target'][0]},{case['target'][1]}", "->",
        ",".join(map(str, after))]))


HEADER = (
    "# coast goto 0x505b6f: types_advanced(type,flag +0x24) slot unit(slot,type,owner,x,y) cities(x,y,owner) tiles(flags byte, owner nibble, terrain, landmass, "
    "in sea.tiles_on_map order) slot0 args(arg,x,y) -> unit_after(orders +0x11, +0xe, goto x +0x14, goto y +0x16)\n")


def run(binary, count, seed=50566):
    o = pc.Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=2000)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    moved = sum(1 for _, a in results if (a[2], a[3]) != (None, None))
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x505b6f with everything it calls (0x505b1f, 0x57073a, the map helpers)",
              "cases": len(results), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
              "scope": __doc__.strip(), "records": moved}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
