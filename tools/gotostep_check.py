#!/usr/bin/env python3
"""The original's Go To step finder 0x48e615 (#562, eleventh slice).

Executes the unpatched civ2.bak routine 0x48e615(unit) under Unicorn on
synthetic contexts, on the harness and 20x20 wrapping map of
tools/pathfinder_check.py. It is the routine behind the human's Go To step
(0x4a3369) and the AI's move planner (0x50a87f): it reads the unit's
destination (record +0x14/+0x16) and answers the direction 0..7 of the next
step, or -1, writing to the unit when it gives up. The callers leave the unit's
civ for the search in 0x5d5850: its owner, or -1 for orders with bit 0x10
(0x4a3369); the counting-steps and roads-only flags 0x5d584c/0x5d5854 are 0.

What it does, in order: no answer for a destination off the map or the unit's
own tile; for a destination one step away, the direction by signs
(0x48c880); for an air unit, nothing more; for the others the route search
0x48c9c5 (pathfinder_check.py) with budget 999 when the destination is under
23 steps away, and otherwise or when it fails the coarse-region fallback
0x48dd22, which answers 0 and leaves the destination alone when the region maps
(0x5deaf0, 0x5deaf4) are empty, as the probe leaves them. Then a greedy
choice among the eight neighbours: the one with the lowest score, which is four
times the sum of the "straightness" of the rest of the way (a human's unit
skips neighbours that make it worse), the two distances and a step cost, plus
one for a neighbour with units on it. Neighbours must be on the map; an air
unit avoids known cities except the destination; a tile owned by another civ
is refused unless the unit is on the wrong side of a domain or zone-of-control
rule and the tile is the destination city. The step cost is the road
multiplier times 4 for a sea or air unit, 1 along a rail, 4 along a road, 4
along a river for a diagonal step, and the terrain's cost times the
multiplier times 4 otherwise (the multiplier times 4 for a unit with at most
one move).

When the choice repeats the planner's last direction reversed (record +0x0d)
for a unit that has moved, or nothing was found, the routine clears the unit's
orders (+0x11 = 0xff) and, except for a human's unit without the record flag
0x8000, spends the rest of its movement (0x56cddc) and for a human's clears the
flag.

The probe sets, per query, the unit's destination, the civ word, +0x0d, the
movement spent, the 0x8000 flag and the orders 0x0c, runs the routine, and
records the answer and the unit's orders, spent-movement-changed bit and flag.
Original callees execute unchanged (tile accessors, wrap and distance helpers,
the search, 0x56b307 / 0x56b1d3, the movement allowance 0x568da2, 0x56cddc);
the coarse-region fallback runs unchanged on its empty maps. Replaced callees:
none of the routine's own. The vectors hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import pathfinder_check as pf  # noqa: E402
import sea_transport_check as sea  # noqa: E402

STEP = 0x48E615
ZONES = (0x5DEAF0, 0x5DEAF4, 0x5DEAF8)  # coarse region maps: land, sea, work
ZONE_AREA, ZONE_W, ZONE_H = 0x7F0000, 0x6705AA, 0x6705AC
CIV_GLOBAL = 0x5D5850
LAND_TYPES, SEA_TYPES = list(pf.LAND), list(pf.SEA)
STEPS = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2))


def densify(case, rng):
    """Land with rivers, roads, rails, owners and cities, in place of blobs."""
    tiles = list(sea.tiles_on_map())
    civs = list(range(1, 8))
    occupied = {u["at"] for u in case["units"]}
    for t in tiles:
        ocean = rng.random() < 0.12
        terrain = au.OCEAN if ocean else rng.randrange(10)
        b0 = terrain | (0x80 if not ocean and rng.random() < 0.3 else 0)
        b1 = 0
        if not ocean and rng.random() < 0.4:
            b1 |= 0x10
            if rng.random() < 0.35:
                b1 |= 0x20
        if t not in occupied and not ocean and rng.random() < 0.05:
            b1 |= rng.choice((0x02, 0x02, 0x42))
        site = rng.choice((0, 0, 0, 1, 2, 3, 4, 5, 6, 7))
        owner = rng.choice(civs + [15, 15, 15])
        if t in occupied:
            owner = next(u["owner"] for u in case["units"] if u["at"] == t)
        elif b1 & 0x02:
            owner = rng.choice(civs)
        case["tile"][t] = [b0, b1, site, "1" if not ocean else "0", owner]
        case["terrain"][t] = terrain
    return case


def step_case(rng):
    base = pf.crowd_case if rng.random() < 0.3 else pf.random_case
    case = base(rng)
    if rng.random() < 0.55:
        case = densify(case, rng)
    # Some air units; the types' zone-of-control flag (bit 0x02 of the flag dword).
    for u in case["units"]:
        if rng.random() < 0.15:
            u["type"] = 40
    case["zoc"] = {t: int(rng.random() < 0.3) for t in pf.TYPES}
    tiles = list(sea.tiles_on_map())
    queries = []
    for _ in range(rng.choice((1, 2, 3, 4))):
        mover = rng.choice(case["units"])
        at = mover["at"]
        kind = rng.random()
        if kind < 0.02:
            goal = (-1, -1)
        elif kind < 0.05:
            goal = at
        elif kind < 0.13:
            goal = rng.choice([(at[0] + dx, at[1] + dy) for dx, dy in STEPS])
            goal = (goal[0] % 20, goal[1]) if 0 <= goal[1] < 20 else at
        elif kind < 0.75:
            near = [t for t in tiles if (min(abs(t[0] - at[0]), 20 - abs(t[0] - at[0]))
                                         + abs(t[1] - at[1])) // 2 <= 7]
            goal = rng.choice(near)
        else:
            goal = rng.choice(tiles)
        queries.append({
            "unit": case["units"].index(mover), "goal": goal,
            "civ": -1 if rng.random() < 0.15 else mover["owner"],
            "last": rng.choice((-1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7)),
            "spent": rng.choice((0, 0, 1, 2)), "flag": int(rng.random() < 0.4)})
    case["queries"] = queries
    case["humans"] = rng.choice((0, 0, 2, 6, 0x0A, 0x7E, 0xFE)) & 0xFF
    return case


def dist(a, b):
    dx = min(abs(a[0] - b[0]), 20 - abs(a[0] - b[0]))
    return (dx + abs(a[1] - b[1])) // 2


def add_unit(case, typ, owner, at):
    """Another unit on a free tile, in an unused slot; its tile's owner nibble follows."""
    if any(u["at"] == at for u in case["units"]) or len(case["units"]) >= 14:
        return None
    slot = next(s for s in range(2, au.SLOTS) if s not in {u["slot"] for u in case["units"]})
    unit = {"type": typ, "owner": owner, "at": at, "orders": 0xFF, "spent": 0, "counter": 0,
            "damage": 0, "veteran": 0, "slot": slot}
    case["units"].append(unit)
    case["placement"].append(slot)
    case["tile"][at][4] = owner
    return unit


def move_unit(case, unit, at):
    """Relocate a unit (to a tile no other unit holds)."""
    if any(u["at"] == at for u in case["units"] if u is not unit):
        return False
    unit["at"] = at
    case["tile"][at][4] = unit["owner"]
    return True


def ocean_tile(case, at):
    case["tile"][at][0] = au.OCEAN
    case["tile"][at][3] = "0"
    case["terrain"][at] = au.OCEAN


def islet(case, at):
    """A one-tile island: a land unit's search from here floods nothing."""
    occupied = {u["at"] for u in case["units"]}
    case["tile"][at][0] = 2
    case["tile"][at][3] = "1"
    case["terrain"][at] = 2
    for dx, dy in STEPS:
        t = ((at[0] + dx) % 20, at[1] + dy)
        if t in case["tile"] and t not in occupied:
            ocean_tile(case, t)


def query(case, mover, goal, rng, civ=None):
    return {"unit": case["units"].index(mover), "goal": goal,
            "civ": mover["owner"] if civ is None else civ,
            "last": rng.choice((-1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7)),
            "spent": rng.choice((0, 0, 1, 2)), "flag": int(rng.random() < 0.4)}


def greedy_case(rng):
    """An island crowd and goals on islets: a land unit's search finds no
    route, so the greedy choice decides (zones of control, allies, cities,
    occupied neighbours, ties between the two diagonals)."""
    case = pf.crowd_case(rng)
    tiles = list(sea.tiles_on_map())
    case["zoc"] = {t: int(rng.random() < 0.25) for t in pf.TYPES}
    for u in case["units"]:
        if rng.random() < 0.12:
            u["type"] = 40
    for t in tiles:  # a few cities, some of them ownerless
        if rng.random() < 0.06 and not any(u["at"] == t for u in case["units"]):
            case["tile"][t][1] |= rng.choice((0x02, 0x02, 0x42))
            case["tile"][t][4] = rng.choice((1, 2, 3, 4, 5, 6, 7, 15))
    queries = []
    for _ in range(rng.choice((2, 3, 4))):
        mover = rng.choice(case["units"])
        at = mover["at"]
        if rng.random() < 0.35:
            goal = ((at[0] + rng.choice((6, 8, 10, -6, -8)) + 20) % 20, at[1])
            for dx, dy in ((2, 0), (1, -1)):  # block the straight step, own stack on a diagonal
                spot = ((at[0] + dx) % 20, at[1] + dy)
                if goal[0] > at[0] and spot in case["tile"] and 1 <= spot[1] <= 18:
                    add_unit(case, rng.choice(LAND_TYPES), rng.choice(
                        [c for c in range(1, 8) if c != mover["owner"]]) if dx == 2
                        else mover["owner"], spot)
        else:
            goal = rng.choice([t for t in tiles if 3 <= dist(t, at) <= 12])
        if not any(u["at"] == goal for u in case["units"]):
            islet(case, goal)
        queries.append(query(case, mover, goal, rng))
    case["queries"] = queries
    case["humans"] = rng.choice((0, 0, 0xFE, 1 << queries[0]["civ"])) & 0xFF
    return case


def coast_case(rng):
    """A sea unit beside an own city on the coast of an island, with the goal
    inland: the sea unit finds no route, and the city is a land tile it may
    enter only as the goal."""
    case = pf.random_case(rng)
    tiles = list(sea.tiles_on_map())
    centre = rng.choice([t for t in tiles if 4 <= t[0] <= 14 and 4 <= t[1] <= 15])
    radius = rng.choice((2, 3))
    land = {t for t in tiles if dist(t, centre) <= radius}
    for t in tiles:
        terrain = rng.randrange(10) if t in land else au.OCEAN
        case["tile"][t] = [terrain, 0, 0, "1" if t in land else "0", 15]
        case["terrain"][t] = terrain
    case["units"], case["placement"] = [], []
    civ = rng.randrange(1, 8)
    ring = [t for t in tiles if dist(t, centre) == radius + 1 and t[0] <= 18 and 1 <= t[1] <= 18]
    start = rng.choice(ring)
    sea_unit = add_unit(case, rng.choice(SEA_TYPES), civ, start)
    coast = [((start[0] + dx) % 20, start[1] + dy) for dx, dy in STEPS]
    coast = [t for t in coast if t in land]
    for t in rng.sample(coast, min(len(coast), rng.choice((1, 2)))):
        case["tile"][t][1] |= 0x02
        case["tile"][t][4] = civ if rng.random() < 0.8 else rng.choice((15, 1, 2, 3))
    for _ in range(rng.choice((0, 1, 2))):
        spot = rng.choice(tiles)
        add_unit(case, rng.choice(SEA_TYPES + LAND_TYPES), rng.randrange(1, 8), spot)
    case["zoc"] = {t: int(rng.random() < 0.3) for t in pf.TYPES}
    case["queries"] = [query(case, sea_unit, centre, rng)]
    if rng.random() < 0.4:
        case["queries"].append(query(case, sea_unit, centre, rng, civ=-1))
    case["humans"] = rng.choice((0, 0, 0xFE)) & 0xFF
    return case


def seam_case(rng):
    """Units on the seam's edge columns with the goal one step away across it."""
    case = pf.random_case(rng)
    case["zoc"] = {t: int(rng.random() < 0.3) for t in pf.TYPES}
    queries = []
    for mover in case["units"][:3]:
        row = rng.randrange(2, 17)
        side = rng.choice((0, 1, 18, 19))
        at = (side + (side + row) % 2, row) if side < 18 else (side - (side + row) % 2, row)
        if not move_unit(case, mover, at):
            continue
        for dx, dy in rng.sample(STEPS, 3):
            goal = ((at[0] + dx) % 20, at[1] + dy)
            if 0 <= goal[1] < 20 and goal in case["tile"]:
                queries.append(query(case, mover, goal, rng))
    case["queries"] = queries or [query(case, case["units"][0], case["units"][0]["at"], rng)]
    case["humans"] = rng.choice((0, 0, 0xFE)) & 0xFF
    return case


def zoc_case(rng):
    """Zones of control on a flat island: an enemy beside the start and beside the
    straight step, the start or the step a city, treaty words of every kind."""
    case = pf.random_case(rng)
    tiles = list(sea.tiles_on_map())
    for t in tiles:
        case["tile"][t] = [2, 0, 0, "1", 15]
        case["terrain"][t] = 2
    case["units"], case["placement"] = [], []
    civ, foreign = rng.sample(range(1, 8), 2)
    start = rng.choice([t for t in tiles if 4 <= t[0] <= 12 and 4 <= t[1] <= 14])
    at = lambda dx, dy: ((start[0] + dx) % 20, start[1] + dy)  # noqa: E731
    mover = add_unit(case, rng.choice(LAND_TYPES), civ, start)
    add_unit(case, rng.choice(LAND_TYPES), foreign, rng.choice((at(1, -1), at(1, 1))))
    if rng.random() < 0.3:
        case["tile"][start][1] |= 0x02
    if rng.random() < 0.3:
        case["tile"][at(2, 0)][1] |= 0x02
        case["tile"][at(2, 0)][4] = civ
    goal = at(rng.choice((6, 8, 10)), 0)
    islet(case, goal)
    case["treaties"] = {(civ, foreign): rng.choice((0, 4, 8, 12, 2)),
                        (civ, rng.randrange(1, 8)): rng.choice((0, 8))}
    case["zoc"] = {t: int(rng.random() < 0.25) for t in pf.TYPES}
    case["queries"] = [query(case, mover, goal, rng), query(case, mover, goal, rng, civ=-1)]
    case["humans"] = rng.choice((0, 0, 1 << civ)) & 0xFF
    return case


def air_case(rng):
    """An air unit with cities (some without an owner) on its straight path."""
    case = pf.random_case(rng)
    tiles = list(sea.tiles_on_map())
    case["units"], case["placement"] = [], []
    civ = rng.randrange(1, 8)
    start = rng.choice([t for t in tiles if 4 <= t[0] <= 12 and 4 <= t[1] <= 14])
    at = lambda dx, dy: ((start[0] + dx) % 20, start[1] + dy)  # noqa: E731
    mover = add_unit(case, 40, civ, start)
    for dx, dy in rng.sample(((2, 0), (1, -1), (1, 1), (2, 0)), 2):
        spot = at(dx, dy)
        case["tile"][spot][1] |= rng.choice((0x42, 0x42, 0x02, 0x40))
        case["tile"][spot][4] = rng.choice((15, 15, civ, rng.randrange(1, 8)))
    case["zoc"] = {t: int(rng.random() < 0.25) for t in pf.TYPES}
    goal = at(rng.choice((6, 8, 10, 2)), 0)
    case["queries"] = [query(case, mover, goal, rng), query(case, mover, at(2, 0), rng)]
    case["humans"] = rng.choice((0, 0, 1 << civ)) & 0xFF
    return case


def prepare(o, case):
    pf.prepare(o, case)
    for typ, zoc in case["zoc"].items():
        base = au.TYPES + 40 * typ + 4
        o.w(base, (o.r(base, "<I") & ~0x2) | (0x2 if zoc else 0), "<I")
    for address in ZONES:
        o.w(address, ZONE_AREA, "<I")
    o.cpu.mem_write(ZONE_AREA, bytes(0x1000))
    o.w(ZONE_W, 5, "<h")
    o.w(ZONE_H, 5, "<h")


def run_case(o, case):
    prepare(o, case)
    results = []
    for q in case["queries"]:
        unit = case["units"][q["unit"]]
        base = au.UNITS + 40 * unit["slot"]
        o.w(base + 0x14, q["goal"][0], "<h")
        o.w(base + 0x16, q["goal"][1], "<h")
        o.w(base + 0x0D, q["last"], "<b")
        o.w(base + 0x0A, q["spent"], "<B")
        o.w(base + 0x11, 0x0C, "<B")
        flags = o.r(base + 6, "<H") & ~0x8000
        o.w(base + 6, flags | (0x8000 if q["flag"] else 0), "<H")
        o.w(pf.GLOBAL_TYPE, 0, "<i")
        o.w(CIV_GLOBAL, q["civ"], "<i")
        o.w(pf.FLAG_A, 0, "<i")
        o.w(pf.FLAG_B, 0, "<i")
        o.w(pf.DEBUG, 0, "<i")
        o.w(0x5D585C, 0, "<i")
        # The search's frame lies below the step finder's: clear that stack too, so
        # that the local it may read before setting (civ -1) is the same on every call.
        o.cpu.mem_write(0x10E000, bytes(0xF00))
        answer = o.call(STEP, unit["slot"])
        results.append((answer, o.r(base + 0x11, "<B"),
                        int(o.r(base + 0x0A, "<B") != q["spent"]),
                        int(o.r(base + 6, "<H") & 0x8000 != 0)))
    return encode(case, results), results


def encode(case, results):
    line = pf.encode(dict(case, queries=[]), []).split(" ")
    # pf.encode wrote an empty query and answer list; replace those fields.
    units = case["units"]
    queries = "+".join(
        f"{units[q['unit']]['slot']},{q['goal'][0]},{q['goal'][1]},{q['civ']},{q['last']},"
        f"{q['spent']},{q['flag']}" for q in case["queries"])
    answers = "+".join(f"{a},{orders:x},{spent},{flag}" for a, orders, spent, flag in results)
    zoc = ",".join(str(case["zoc"][t]) for t in pf.TYPES)
    return " ".join(line[:6] + [queries, zoc, answers])


HEADER = (
    "# step finder 0x48e615: first_target(unused) human_mask,restricted(unused) types(as "
    "tools/pathfinder_check.py) treaties units(slot,type,owner,x,y) tiles(7 hex chars each, "
    "as pathfinder_check) queries(unit_slot,goal_x,goal_y,civ_global(-1 none),last_dir_+0x0d,"
    "spent_+0x0a_before,flag_0x8000_before) zoc_flags(type 20 21 22 23 30 31 32 40: bit 0x02 of "
    "the type flag dword) -> answers(direction or -1,orders_+0x11_hex,spent_changed,flag_0x8000_after)\n")


def run(binary, count, seed=5621):
    o = pf.Original(binary)
    rng = random.Random(seed)
    # One context in four is a crowd with ocean goals, one in eight each a coast, a
    # seam, a zone of control and an air unit among cities; the rest are mixed worlds.
    make = {1: greedy_case, 3: greedy_case, 5: coast_case, 7: seam_case, 2: zoc_case,
            6: air_case}
    return [run_case(o, make.get(n % 8, step_case)(rng)) for n in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=800, help="contexts")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    answers, queries = {}, 0
    gave_up = spent = flagged = 0
    for _, res in results:
        for answer, orders, changed, flag in res:
            queries += 1
            answers[str(answer)] = answers.get(str(answer), 0) + 1
            gave_up += orders == 0xFF
            spent += changed
            flagged += flag
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x48e615 (step finder), 0x48c9c5 (route search), 0x48dd22 (coarse "
                    "fallback, on empty region maps), tile accessors, wrap/distance helpers",
        "replacement_callees": {"UI": "as tools/airlift_paradrop_check.py"},
        "cases": len(results),
        "queries": queries,
        "orders_cleared": gave_up,
        "movement_spent": spent,
        "flag_0x8000_after": flagged,
        "answers": dict(sorted(answers.items())),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "queries", "orders_cleared",
                                             "movement_spent", "flag_0x8000_after", "answers",
                                             "vectors_sha256")}))


if __name__ == "__main__":
    main()
