#!/usr/bin/env python3
"""Three small helpers of the original AI's ferrying blocks (#114): `0x435ca5`, `0x50cd73` and `0x5691ed`.

Executes the unpatched civ2.bak routines under Unicorn on the harness and 20x20 wrapping map of tools/pillage_check.py,
with everything they call:

* `0x435ca5(city, other)`: whether `other` touches a body of water (landmass number of an ocean neighbour) that `city`
  touches, by `0x4358f8`, over `city`'s eight neighbours;
* `0x50cd73(civ, landmass)`: a weight of the civ's city count on the landmass (`0x5f6e70[civ][landmass]`): 3 for each of
  the first five, 2 for each of the next five, 1 for the next five;
* `0x5691ed(x, y, map)`: the head of the stack of the first unit (by slot) on the tile, -1 for none; with the global
  `0x5de648` set a tile whose flag byte says no unit answers -1 at once.

The vectors hold synthetic maps and numbers only.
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

SHARE, WEIGHT, HEAD_AT = 0x435CA5, 0x50CD73, 0x5691ED
CITY_COUNTS, FAST_FLAG, UNIT_COUNT = 0x5F6E70, 0x5DE648, 0x607666
STRIDE = 3348


def random_case(rng):
    case = ua.random_case(rng)
    mover = case["units"][0]
    if not mover["owner"]:
        mover["owner"] = rng.randrange(1, 8)
    case["slot0"] = 0
    # More cities, on a sea with several bodies of water.
    tiles = list(sea.tiles_on_map())
    case["cities"] = []
    for _ in range(rng.choice((2, 3, 4, 6, 8))):
        t = rng.choice(tiles)
        if t not in {u["at"] for u in case["units"]} and t not in {c["at"] for c in case["cities"]}:
            case["cities"].append({"at": t, "owner": rng.randrange(1, 8), "airport": False, "lifted": False})
    case["landmass"] = {}
    for t in tiles:
        ocean = case["terrain"][t] == au.OCEAN
        case["landmass"][t] = rng.choice((2, 3, 4, 5, 0xFF)) if ocean else rng.choice((1, 1, 6, 0))
    # Units stacked on the mover's tile and a second tile.
    slot = max(u["slot"] for u in case["units"]) + 1
    for at in (mover["at"], rng.choice(tiles)):
        owner = mover["owner"] if at == mover["at"] else rng.randrange(1, 8)
        if any(u["at"] == at and u["owner"] != owner for u in case["units"]):
            continue
        for _ in range(rng.choice((0, 1, 2, 3))):
            if slot < au.SLOTS:
                case["units"].append({"type": rng.choice(sorted(au.UNIT_TYPES)), "owner": owner, "at": at,
                                      "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0, "veteran": 0,
                                      "slot": slot})
                case["placement"].append(slot)
                slot += 1
    rng.shuffle(case["placement"])
    return case


def run_case(o, case):
    pc.setup(o, case)
    for t in sea.tiles_on_map():
        o.w(sea.TILE_BASE + sea.stored(*t) * 6 + 3, case["landmass"][t], "<B")
    o.w(UNIT_COUNT, au.SLOTS, "<h")
    rng = random.Random(len(case["cities"]) * 1000 + case["units"][0]["slot"] + case["landmass"][case["units"][0]["at"]])
    base = 1  # the first city slot (slot0 is 0: slot 0 is a dead city)
    shares = []
    for a in range(len(case["cities"])):
        for b in range(len(case["cities"])):
            shares.append((a + base, b + base, o.call(SHARE, a + base, b + base)))
    counts = []
    for _ in range(12):
        civ, lm = rng.randrange(1, 8), rng.choice((0, 1, 2, 3, 6, 0xFF))
        n = rng.choice((0, 1, 2, 4, 5, 6, 9, 10, 11, 14, 15, 16, 20, 40, 200))
        o.w(CITY_COUNTS + civ * STRIDE + lm, n, "<B")
        counts.append((civ, lm, n, o.call(WEIGHT, civ, lm)))
    heads = []
    spots = [u["at"] for u in case["units"]] + [(0, 0)] + rng.sample(list(sea.tiles_on_map()), 6)
    for at in spots:
        for flag in (0, 1):
            o.w(FAST_FLAG, flag, "<I")
            heads.append((at, flag, o.call(HEAD_AT, at[0], at[1], 0)))
    return encode(case, shares, counts, heads, o), None


def j(values):
    return "+".join(map(str, values)) or "-"


def encode(case, shares, counts, heads, o):
    units = j(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}" for u in case["units"])
    cities = j(f"{c['at'][0]},{c['at'][1]},{c['owner']}" for c in case["cities"])
    tiles = ",".join(
        f"{ap.tile_word(o, t):02x}{o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 5, '<B') >> 4:x}"
        f"{o.r(sea.TILE_BASE + sea.stored(*t) * 6, '<B') & 15:x}{case['landmass'][t]:02x}"
        for t in sea.tiles_on_map())
    links = j(f"{u['slot']}:{o.r(au.UNITS + 40 * u['slot'] + 0x1A, '<h')}:{o.r(au.UNITS + 40 * u['slot'] + 0x1C, '<h')}"
              for u in case["units"])
    return " ".join(map(str, [
        units, cities, tiles, links, "->", j(f"{a}:{b}:{r}" for a, b, r in shares),
        j(f"{civ}:{lm}:{n}:{r}" for civ, lm, n, r in counts),
        j(f"{at[0]}:{at[1]}:{flag}:{r}" for at, flag, r in heads)]))


HEADER = (
    "# ferrying helpers: units(slot,type,owner,x,y) cities(x,y,owner; slots from 1) tiles(flags byte, owner nibble, terrain, landmass "
    "hex byte, in sea.tiles_on_map order) links(slot:prev:next) -> shares(city:other:answer) weights(civ:landmass:count:answer) "
    "heads(x:y:fast_flag:answer)\n")


def run(binary, count, seed=435):
    o = pc.Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=1500)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": "0x435ca5, 0x50cd73, 0x5691ed with everything they call",
              "cases": len(results), "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
              "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
