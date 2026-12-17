#!/usr/bin/env python3
"""The original's coarse region maps and Go To's fallback (#562, thirteenth step on the finder).

Executes the unpatched civ2.bak routines under Unicorn on synthetic 48 x 36
wrapping worlds (the harness of tools/gotostep_check.py, resized so that a
destination can lie 23 or more steps away):

* the builder `0x523e40`, which fills the two coarse region maps `0x5deaf0`
  (land) and `0x5deaf4` (sea) of the current map, one byte for every 4 x 4
  block of tiles (the saved `2 * ceil(w/4) * ceil(h/4)` block before the
  landmass table), with its helper `0x524143`;
* the fallback `0x48dd22(x, y, goal_x, goal_y)` of the Go To step finder
  `0x48e615`, which looks for a waypoint through those maps, with `0x48e33b`,
  `0x48e297` and `0x48dbe4` under it; and
* the whole step finder `0x48e615` on the same worlds, so that destinations at
  23 steps or more (which only the fallback and the greedy choice answer) are
  covered end to end.

Every callee runs unchanged: the route search `0x48c9c5`, the tile accessors
(`0x4030f0`, `0x57012c`, `0x5701d1`, ...), the wrap and distance helpers and the
original CRT memset. Replaced callees: the map selector `0x56e2c3` and the UI
pump `0x40325c` (the builder calls them per map and per column; the probe has
one map), as tools/gotostep_check.py for the rest. The debug flag `0x5d585c`
is 0 (the routine would set the search's debug-drawing word `0x5d5858`).

The vectors hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import gotostep_check as gs  # noqa: E402
import pathfinder_check as pf  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import unit_loss_check as ul  # noqa: E402

W, H = 50, 34
CW, CH = (W + 3) >> 2, (H + 3) >> 2
for module in (sea, au, ul, ap, pf, gs):
    if hasattr(module, "W"):
        module.W = W
    if hasattr(module, "H"):
        module.H = H

BUILD, FALLBACK = 0x523E40, 0x48DD22
AREAS = {0x5DEAF0: 0x7F0000, 0x5DEAF4: 0x7F1000, 0x5DEAF8: 0x7F2000}
MAP_COUNT, CUR_MAP = 0x6705AE, 0x6762F8
STEPS = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2))
LAND_TYPES, SEA_TYPES = (20, 21, 22, 23), (30, 31, 32)
# The two types 0x48dbe4 substitutes for the unit's own: 2 (land) and 0x21 (sea).
STAND_IN = {2: 20, 0x21: 31}


class Original(gs.pf.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE

        def stub(cpu, _address, _size, _):
            self._return(cpu, 0)

        for address in (0x56E2C3, 0x40325C):
            self.cpu.hook_add(UC_HOOK_CODE, stub, begin=address, end=address)


def components(terrain, tiles):
    """Landmass ids: the 8-neighbour components of land and of ocean."""
    ids, count = {}, 0
    for t in tiles:
        if t in ids:
            continue
        count += 1
        ids[t] = count
        sea_comp = terrain[t] == au.OCEAN
        stack = [t]
        while stack:
            a = stack.pop()
            for dx, dy in STEPS:
                b = ((a[0] + dx) % W, a[1] + dy)
                if b in terrain and b not in ids and (terrain[b] == au.OCEAN) == sea_comp:
                    ids[b] = count
                    stack.append(b)
    return {t: i % 250 + 1 for t, i in ids.items()}


def world_case(rng):
    """Blobs of land with rivers, roads, rails, cities and owners, and some units."""
    case = pf.random_case(rng)
    tiles = list(sea.tiles_on_map())
    ocean_share = rng.choice((0.35, 0.5, 0.65, 0.8))
    centres = [(rng.randrange(W), rng.randrange(H), rng.randrange(3, 9))
               for _ in range(rng.randrange(2, 9))]

    def land(t):
        for cx, cy, r in centres:
            dx = min(abs(t[0] - cx), W - abs(t[0] - cx))
            if (dx + abs(t[1] - cy)) // 2 <= r and rng.random() < 0.93:
                return True
        return rng.random() > ocean_share + 0.1

    terrain, tile = {}, {}
    civs = list(range(1, 8))
    for t in tiles:
        is_land = land(t)
        terrain[t] = rng.randrange(10) if is_land else au.OCEAN
    for t in tiles:
        ocean = terrain[t] == au.OCEAN
        b0 = terrain[t] | (0x80 if not ocean and rng.random() < 0.25 else 0)
        b1 = 0
        if not ocean and rng.random() < 0.35:
            b1 |= 0x10
            if rng.random() < 0.3:
                b1 |= 0x20
        if not ocean and rng.random() < 0.04:
            b1 |= rng.choice((0x02, 0x02, 0x42))
        owner = rng.choice(civs + [15, 15, 15]) if not ocean else 15
        tile[t] = [b0, b1, rng.choice((0, 0, 0, 1, 2, 3, 4, 5, 6, 7)), 0, owner]
    ids = components(terrain, tiles)
    for t in tiles:
        tile[t][3] = ids[t]
    case["terrain"], case["tile"] = terrain, tile
    case["restricted"] = False
    case["units"], case["placement"] = [], []
    slots = list(range(2, au.SLOTS))
    rng.shuffle(slots)
    used = set()
    for _ in range(rng.randrange(4, 9)):
        typ = rng.choice(LAND_TYPES + SEA_TYPES + (40, 40))
        want = au.OCEAN if typ in SEA_TYPES else None
        spots = [t for t in tiles if (terrain[t] == au.OCEAN) == (want is not None)
                 and t not in used] if typ != 40 else [t for t in tiles if t not in used]
        if not case["units"]:  # the harness's setup touches the first unit's neighbour
            spots = [t for t in spots if 2 <= t[1] <= H - 3 and 2 <= t[0] <= W - 3]
        if not spots:
            continue
        at = rng.choice(spots)
        used.add(at)
        owner = rng.randrange(1, 8)
        slot = slots.pop()
        case["units"].append({"type": typ, "owner": owner, "at": at, "orders": 0xFF,
                              "spent": 0, "counter": 0, "damage": 0, "veteran": 0, "slot": slot})
        case["placement"].append(slot)
        tile[at][4] = owner
    if not case["units"]:
        return world_case(rng)
    case["roles"] = dict(case["roles"])
    case["roles"][2] = case["roles"][20]
    case["roles"][0x21] = case["roles"][31]
    case["zoc"] = {t: int(rng.random() < 0.3) for t in pf.TYPES}
    case["humans"] = rng.choice((0, 0, 2, 6, 0x0A, 0x7E, 0xFE)) & 0xFF
    queries, steps = [], []
    for _ in range(rng.randrange(4, 8)):
        typ = rng.choice(LAND_TYPES + SEA_TYPES)
        sea_kind = typ in SEA_TYPES
        pool = [t for t in tiles if (terrain[t] == au.OCEAN) == sea_kind] or tiles
        if rng.random() < 0.15:
            pool = tiles
        start, goal = rng.choice(pool), rng.choice(pool if rng.random() < 0.8 else tiles)
        queries.append({"at": start, "goal": goal, "type": typ,
                        "civ": -1 if rng.random() < 0.2 else rng.randrange(1, 8)})
    ground = [u for u in case["units"] if u["type"] != 40] or case["units"]
    flyers = [u for u in case["units"] if u["type"] == 40]
    for _ in range(rng.randrange(2, 5)):
        # Air units skip the fallback (0x48e7ec jumps to the greedy choice): some movers fly.
        mover = rng.choice(flyers) if flyers and rng.random() < 0.3 else rng.choice(ground)
        pool = tiles
        if rng.random() < 0.6:
            far = [t for t in tiles if gs_dist(t, mover["at"]) >= 20]
            pool = far or tiles
        goal = rng.choice(pool)
        steps.append({"unit": case["units"].index(mover), "goal": goal,
                      "civ": -1 if rng.random() < 0.15 else mover["owner"],
                      "last": rng.choice((-1, -1, -1, 0, 1, 2, 3, 4, 5, 6, 7)),
                      "spent": rng.choice((0, 0, 1, 2)), "flag": int(rng.random() < 0.4)})
    case["fall"], case["queries"] = queries, steps
    return case


def gs_dist(a, b):
    dx = min(abs(a[0] - b[0]), W - abs(a[0] - b[0]))
    return (dx + abs(a[1] - b[1])) // 2


def prepare(o, case):
    pf.prepare(o, dict(case, tile={t: [b0, b1, site, "0", owner]
                                   for t, (b0, b1, site, _lm, owner) in case["tile"].items()}))
    for t, (_b0, _b1, _site, lm, _owner) in case["tile"].items():
        o.w(sea.TILE_BASE + sea.stored(*t) * 6 + 3, lm, "<B")
    for stand, source in STAND_IN.items():
        o.cpu.mem_write(au.TYPES + 40 * stand, bytes(o.cpu.mem_read(au.TYPES + 40 * source, 40)))
    for typ, zoc in case["zoc"].items():
        base = au.TYPES + 40 * typ + 4
        o.w(base, (o.r(base, "<I") & ~0x2) | (0x2 if zoc else 0), "<I")
    for pointer, area in AREAS.items():
        o.w(pointer, area, "<I")
    o.cpu.mem_write(0x7F0000, bytes(0x3000))
    o.w(0x6705AA, CW, "<h")
    o.w(0x6705AC, CH, "<h")
    o.w(MAP_COUNT, 0, "<h")
    o.w(CUR_MAP, 0, "<i")


def globals_for(o, typ, civ):
    o.w(pf.GLOBAL_TYPE, typ, "<i")
    o.w(gs.CIV_GLOBAL, civ, "<i")
    o.w(pf.FLAG_A, 0, "<i")
    o.w(pf.FLAG_B, 0, "<i")
    o.w(pf.DEBUG, 0, "<i")
    o.w(0x5D585C, 0, "<i")
    # The frame below the routine: clear it, so a stale local cannot differ between runs.
    o.cpu.mem_write(0x10E000, bytes(0xF00))


def read_maps(o):
    return (bytes(o.cpu.mem_read(AREAS[0x5DEAF0], CW * CH)),
            bytes(o.cpu.mem_read(AREAS[0x5DEAF4], CW * CH)))


def cache_state(o):
    count, crc = pf.digest(o)
    return (o.r(pf.CACHE_X, "<i"), o.r(pf.CACHE_Y, "<i"), count, crc)


def run_case(o, case):
    prepare(o, case)
    globals_for(o, 20, -1)
    o.call(BUILD)
    land, sea_map = read_maps(o)
    built = cache_state(o)
    o.w(0x5D584C, 0, "<i")
    fall = []
    for q in case["fall"]:
        globals_for(o, q["type"], q["civ"])
        o.w(0x628BC0, q["goal"][0], "<i")
        o.w(0x628BC4, q["goal"][1], "<i")
        o.cpu.mem_write(AREAS[0x5DEAF8], bytes(CW * CH))
        answer = o.call(FALLBACK, q["at"][0], q["at"][1], q["goal"][0], q["goal"][1])
        scratch = bytes(o.cpu.mem_read(AREAS[0x5DEAF8], CW * CH))
        fall.append((answer, o.r(0x628BC0, "<i"), o.r(0x628BC4, "<i"), o.r(pf.GLOBAL_TYPE, "<i"),
                     o.r(gs.CIV_GLOBAL, "<i"), zlib.crc32(scratch), *cache_state(o)))
    steps = []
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
        globals_for(o, 0, q["civ"])
        answer = o.call(gs.STEP, unit["slot"])
        steps.append((answer, o.r(base + 0x11, "<B"), int(o.r(base + 0x0A, "<B") != q["spent"]),
                      int(o.r(base + 6, "<H") & 0x8000 != 0)))
    return encode(case, land, sea_map, built, fall, steps), (land, sea_map, fall, steps)


def encode(case, land, sea_map, built, fall, steps):
    tiles = "".join(f"{b0:02x}{b1:02x}{site}{lm:02x}{owner:x}"
                    for t in sea.tiles_on_map() for b0, b1, site, lm, owner in [case["tile"][t]])
    units = "+".join(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}"
                     for u in case["units"])
    types = "+".join(f"{t},{flags:#x},{role},{'-' if move is None else move},{adv:#x}"
                     for t, (role, flags, move, adv) in sorted(case["roles"].items()))
    treaties = "+".join(f"{a}>{b}:{w:#x}" for (a, b), w in sorted(case["treaties"].items())) or "-"
    zoc = ",".join(str(case["zoc"][t]) for t in pf.TYPES)
    fall_q = "+".join(f"{q['at'][0]},{q['at'][1]},{q['goal'][0]},{q['goal'][1]},{q['type']},"
                      f"{q['civ']}" for q in case["fall"])
    fall_r = "+".join(",".join(f"{v:x}" if i == 5 else str(v) for i, v in enumerate(r))
                      for r in fall)
    step_q = "+".join(f"{case['units'][q['unit']]['slot']},{q['goal'][0]},{q['goal'][1]},"
                      f"{q['civ']},{q['last']},{q['spent']},{q['flag']}" for q in case["queries"])
    step_r = "+".join(f"{a},{orders:x},{spent},{flag}" for a, orders, spent, flag in steps)
    built_s = ",".join(str(v) for v in built)
    return " ".join([str(case["humans"]), types, treaties, units, tiles, zoc,
                     land.hex() + "/" + sea_map.hex(), built_s, fall_q, fall_r, step_q, step_r])


HEADER = (
    f"# region maps 0x523e40 + fallback 0x48dd22 + step finder 0x48e615 on {W}x{H} worlds: "
    "human_mask types(type,flags,role,move_byte(-: as built),adv; incl. stand-ins 2 and 33) "
    "treaties units(slot,type,owner,x,y) tiles(8 chars each: terrain/river byte, improvements byte, "
    "site digit, landmass 2 hex, owner nibble) zoc_flags(types 20 21 22 23 30 31 32 40) "
    "land_map/sea_map(hex, built map) cache_after_build(target_x,target_y,costs_nonzero,crc) "
    "fallback_queries(x,y,goal_x,goal_y,type_global,civ_global) -> "
    "(answer,out_x,out_y,type_global_after,civ_global_after,scratch_crc,cache x,y,count,crc) "
    "step_queries(slot,goal_x,goal_y,civ,last,spent,flag) -> (answer,orders_hex,spent,flag)\n")


def run(binary, count, seed=5630):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, world_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=300)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    cells = linked = found = waypoints = far = 0
    answers = {}
    for _, (land, sea_map, fall, steps) in results:
        cells += sum(1 for b in land + sea_map if b)
        linked += sum(bin(b).count("1") for b in land + sea_map)
        for r in fall:
            found += r[0] != 0
        for r in steps:
            answers[str(r[0])] = answers.get(str(r[0]), 0) + 1
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x523e40 (builder), 0x524143, 0x48dd22 (fallback), 0x48e33b, 0x48e297, "
                    "0x48dbe4, 0x48e615 (step finder), 0x48c9c5 (route search), tile accessors",
        "replacement_callees": {"0x56e2c3": "map selector (one map)", "0x40325c": "UI pump"},
        "world": f"{W}x{H}, coarse {CW}x{CH}",
        "cases": len(results),
        "fallback_queries": sum(len(r[2]) for _, r in results),
        "fallback_found": found,
        "step_queries": sum(len(r[3]) for _, r in results),
        "step_answers": dict(sorted(answers.items())),
        "region_cells_nonzero": cells,
        "region_links": linked,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("scope", "routines")}))


if __name__ == "__main__":
    main()
