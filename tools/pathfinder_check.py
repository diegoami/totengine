#!/usr/bin/env python3
"""The original's route search 0x48c9c5 (#562, tenth slice).

Executes the unpatched civ2.bak routine 0x48c9c5(x, y, budget) under Unicorn on
synthetic contexts, on the harness and 20x20 wrapping map of
tools/airlift_paradrop_check.py. It is the original's pathfinder proper: the Go
To step finder 0x48e615 and the reinforcement 0x540f35 (and the AI) call it with
the unit's type (0x5d5848), its civ (0x5d5850, -1 for none), the destination
(0x628bc0, 0x628bc4) and the flag words 0x5d584c and 0x5d5854 in globals, and
the start `(x, y)` and a cost budget in the arguments. It answers the
direction 0..7 (the offset tables 0x5d1600/0x5d1610) of the best first step
from the start, or -1.

The search floods outward from the **destination** over a 48 x 48 cost map
(0x66d4b0, one dword a cell, the cell of a tile `(rx, ry)` away from the
destination being `a = (rx + ry) >> 1`, `b = rx - a`, at `(b + 24) * 48 + a + 24`),
with a first-in first-out ring queue of 0x900 entries (0x628be8/0x62afe8). The
cost of the destination is 1; a step adds the step cost and a cell is
re-queued whenever its cost improves. Entries costlier than the budget are
not expanded; popping the start shrinks the budget to its cost and does not
expand it; the flood ends when the queue is empty, when head wraps to 0, or
when the tail meets the head. The cost map and its destination are **cached**
(0x62d3ec, 0x628bd8): a call for the same destination whose start already has
a cost does not search again, whatever the budget, the unit type or the civ
of the earlier flood. The first step is the neighbour of the start with a
cost below the start's, minimising its cost plus the step cost from the start,
ties going to the nearer one to the destination (0x566dad). With the 0x5d584c
flag a step costs 1: in the flood the resource, own-tile and treaty charges
still follow, in the first-step choice nothing does. The routine's frame is
cleared before each call (a local it can read before setting, the holder with
a civ of -1, would otherwise be a stale value of the last call).

The probe runs one to three queries on the same destination in a context (the
second and third can be cache hits) and records, for each, the answer, whether
the routine flooded and the cost map's non-zero cell count and CRC.

Original callees execute unchanged: the tile accessors (0x56fff0, 0x570f15,
0x5700ff, 0x57024c, 0x57042e, 0x57054f, 0x570169, 0x570599, 0x5705e9, 0x57012c,
0x57073a, 0x5701d1), the wrap and distance helpers (0x566ae2, 0x566b9e,
0x566d26, 0x566dad), the stack walkers (0x5691ed, 0x56909a, 0x568fdf, 0x56b92f,
0x56b0d3) and the CRT memset. Replaced callees (declared in the report): none
of the search's own; the debug map drawing at its end is off (0x5d5858 is 0).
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
import sea_transport_check as sea  # noqa: E402

SEARCH = 0x48C9C5
FLOOD = 0x48CB59  # the cache miss: the cost map is cleared here
POP = 0x48CBC9  # one queue entry popped
FULL = 0x48DB22  # the tail met the head: the flood ends
GLOBAL_TYPE, GLOBAL_CIV, GLOBAL_TARGET = 0x5D5848, 0x5D5850, (0x628BC0, 0x628BC4)
FLAG_A, FLAG_B, DEBUG = 0x5D584C, 0x5D5854, 0x5D5858
CACHE_X, CACHE_Y = 0x62D3EC, 0x628BD8
COSTS, CELLS = 0x66D4B0, 48 * 48
LANDING = 0x66F8C6  # per-map table, 24 bytes a terrain: -2 = illegal for the type
RESTRICTED = 0x61BCAC  # per-landmass words, 40 bytes each: 1 = a ship may not start there
LAND, SEA = (20, 21, 22, 23), (30, 31, 32)
TYPES = LAND + SEA + (40,)
TREATY = 0x5F68C8
LANDMASS = {"0": 0, "1": 1, "2": 2, "3": 3, "4": 4, "f": 0x3F}


class Original(ap.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.flooded, self.pops, self.full = False, 0, False
        self.stats = []  # (pops, ring full) of every call
        self.cpu.hook_add(UC_HOOK_CODE, self._flood, begin=FLOOD, end=FLOOD)
        self.cpu.hook_add(UC_HOOK_CODE, self._pop, begin=POP, end=POP)
        self.cpu.hook_add(UC_HOOK_CODE, self._full, begin=FULL, end=FULL)

    def _flood(self, *_):
        self.flooded = True

    def _pop(self, *_):
        self.pops += 1

    def _full(self, *_):
        self.full = True

    def call(self, routine, *args):
        # The flood of a wide map takes more than the base harness's step limit.
        self.popups, self.draws = [], 0
        frame = struct.pack("<I", sea.SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(0x10F000, frame)
        # The routine's frame is below the return address; clear it so that a
        # local it reads before setting (the holder in the first-step choice
        # when the civ is -1) is the same on every call, not a stale value.
        self.cpu.mem_write(0x10EF00, bytes(0xFC))
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(routine, sea.SENTINEL, count=400_000_000)
        assert self.cpu.reg_read(self.ip) == sea.SENTINEL, f"{routine:#x} did not return"
        return struct.unpack("<i", struct.pack("<I", self.cpu.reg_read(self.ax)))[0]


def blobs(rng, tiles, terrain):
    """Land blobs on the ocean: terrain ids, landmass chars."""
    land = {}
    for index in range(rng.choice((1, 2, 3, 4))):
        cx, cy = rng.choice(tiles)
        radius = rng.choice((2, 3, 4, 5))
        for t in tiles:
            dx = min(abs(t[0] - cx), 20 - abs(t[0] - cx))
            if (dx + abs(t[1] - cy)) // 2 <= radius and rng.random() < 0.9:
                land[t] = str(1 + index % 3)
    for t in tiles:
        terrain[t] = rng.randrange(10) if t in land else au.OCEAN
    return land


def random_case(rng):
    tiles = list(sea.tiles_on_map())
    terrain = {}
    land = blobs(rng, tiles, terrain)
    tile = {}
    for t in tiles:
        on_land = t in land
        b0 = terrain[t] | (0x80 if on_land and rng.random() < 0.15 else 0) \
            | (0x40 if rng.random() < 0.08 else 0)
        b1 = 0
        if on_land and rng.random() < 0.25:
            b1 |= 0x10
            if rng.random() < 0.3:
                b1 |= 0x20
        site = rng.choice((0,) * 9 + (1, 2, 3, 4, 5, 6, 7)) if on_land else (
            rng.randrange(1, 8) if rng.random() < 0.05 else 0)
        lm = land.get(t, "0")
        if on_land and rng.random() < 0.02:
            lm = rng.choice(("f", "4"))
        elif not on_land and rng.random() < 0.12:
            lm = rng.choice(("f", "4", "4"))  # a restricted or an unnumbered water
        tile[t] = [b0, b1, site, lm, 15]
    civs = list(range(1, 8))
    units = []
    # Units stay off the map's edge rows and last column: the harness's setup
    # looks one step away from the first unit.
    inside = [t for t in tiles if t[0] <= 18 and 1 <= t[1] <= 18]
    for _ in range(rng.choice((0, 1, 2, 3, 4, 6, 8))):
        at = rng.choice(inside)
        who = rng.choice(civs)
        if all(u["owner"] == who for u in units if u["at"] == at) and len(units) < 13:
            units.append({"type": rng.choice(LAND + LAND + SEA), "owner": who, "at": at,
                          "orders": 0xFF, "spent": 0, "counter": 0, "damage": 0, "veteran": 0})
    for u in units:
        tile[u["at"]][4] = u["owner"]
    for t in tiles:
        if t in {u["at"] for u in units}:
            continue
        if rng.random() < 0.05 and t in land:
            tile[t][1] |= 0x02
            tile[t][4] = rng.choice(civs)
        elif rng.random() < 0.03 and t in land:
            tile[t][1] |= rng.choice((0x40, 0x42))
            tile[t][4] = rng.choice(civs + [15])
        elif rng.random() < 0.1:
            tile[t][4] = rng.choice(civs + [15])
    if not units:
        units.append({"type": 20, "owner": 1, "at": inside[0], "orders": 0xFF, "spent": 0,
                      "counter": 0, "damage": 0, "veteran": 0})
        tile[inside[0]][4] = 1
    land_tiles = [t for t in tiles if t in land]
    sea_tiles = [t for t in tiles if t not in land or tile[t][1] & 2]
    target = rng.choice(tiles)
    if rng.random() < 0.7:
        target = rng.choice(land_tiles or tiles)
    queries = []
    for _ in range(rng.choice((1, 1, 2, 2, 3))):
        kind = rng.choice(("land",) * 7 + ("sea",) * 3 + ("air",))
        typ = {"land": rng.choice(LAND), "sea": rng.choice(SEA), "air": 40}[kind]
        pool = land_tiles if kind == "land" else sea_tiles if kind == "sea" else tiles
        if kind == "land" and target in land and rng.random() < 0.75:
            pool = [t for t in land_tiles if land[t] == land[target]]
        at = rng.choice(pool if pool and rng.random() < 0.85 else tiles)
        queries.append({
            "at": at, "type": typ, "civ": rng.choice(civs + civs[:3] + [-1]),
            "budget": rng.choice((0, 3, 6, 9, 12, 24, 40, 60, 100, 999, rng.randrange(1, 200))),
            "a": int(rng.random() < 0.06), "b": int(rng.random() < 0.06)})
    if queries[0]["type"] in SEA and rng.random() < 0.7:
        target = rng.choice(sea_tiles or tiles)
    for index, q in enumerate(queries):
        q["target"] = target if index == 0 or rng.random() > 0.3 else rng.choice(
            tiles + [t for t in ((target[0], target[1] + 2), (target[0] + 2, target[1]),
                                 (target[0], target[1] - 2)) if t in set(tiles)] * 8)
    roles = {t: (rng.choice((0, 1, 1, 2, 3, 4, 5, 6)),
                 rng.choice((0, 0, 0x20, 0x200, 0x220)),
                 rng.choice((None, None, None, 3, 6, 9)),
                 0x10 if t in SEA or rng.random() < 0.03 else 0) for t in TYPES}
    treaties = {}
    for a in civs:
        for b in civs + [0]:
            if (a != b or rng.random() < 0.1) and rng.random() < 0.35:
                treaties[(a, b)] = rng.choice((8, 4, 4, 8 | 4, 0x2000, 2))
    order = list(range(len(units)))
    rng.shuffle(order)
    order.remove(0)
    order.insert(rng.randrange(len(order) + 1), 0)
    for slot, u in zip(rng.sample(range(2, au.SLOTS), len(units)), units):
        u["slot"] = slot
    return {
        "kind": "path", "variant": "", "terrain": terrain, "units": units, "cities": [],
        "seed": rng.randrange(1 << 31), "difficulty": 0,
        "humans": rng.choice((0, 0, 2, 6, 0x0A, 0x7E)) & 0xFF, "net": 1, "range": 4,
        "treaties": treaties, "verdict": 0, "answer": 0, "pick": -1, "target": target,
        "origin_flags": 0, "tile": tile, "roles": roles, "queries": queries,
        "restricted": rng.random() < 0.3,
        "placement": [units[i]["slot"] for i in order],
    }


def stress_case(rng):
    """A map of land cut with roads and rails, a start the flood cannot enter.

    The flood of such a map queues a tile again and again (the costs differ a
    step to step, and the queue is first in first out), which is the only
    way to wrap the 0x900-entry ring in the 20 x 20 world.
    """
    case = random_case(rng)
    tiles = list(sea.tiles_on_map())
    inside = [t for t in tiles if t[0] <= 18 and 1 <= t[1] <= 18]
    start = rng.choice(inside)
    for t in tiles:
        b1 = case["tile"][t][1] & 0x03  # keep cities and occupants
        for bit, chance in ((0x10, 0.3), (0x20, 0.3)):
            if rng.random() < chance:
                b1 |= bit
        case["tile"][t][:2] = [
            rng.choice((2, 3, 4, 5, 5, 9)) | (0x80 if rng.random() < 0.75 else 0)
            | (0x40 if rng.random() < 0.1 else 0), b1]
        case["tile"][t][3] = "1"
        case["terrain"][t] = case["tile"][t][0] & 0x0F
    case["tile"][start][0] = au.OCEAN
    case["terrain"][start] = au.OCEAN
    land = [t for t in tiles if t != start]
    case["target"] = rng.choice(land)
    for q in case["queries"]:
        q["type"], q["at"], q["budget"], q["civ"] = rng.choice(LAND), start, 999, -1
        q["a"] = q["b"] = 0
        q["target"] = case["target"]
    return case


def crowd_case(rng):
    """One island with the mover's civ's stacks around the start and foreign
    stacks beside them: the own-tile charge, its role count, the foreign
    neighbour and ally tests and the blocked foreign tiles."""
    case = random_case(rng)
    tiles = list(sea.tiles_on_map())
    inside = [t for t in tiles if t[0] <= 18 and 1 <= t[1] <= 18]
    civ = rng.randrange(1, 8)
    for t in tiles:
        b0 = rng.randrange(10) | (0x80 if rng.random() < 0.1 else 0)
        case["tile"][t] = [b0, case["tile"][t][1] & 0x30,
                           rng.randrange(1, 8) if rng.random() < 0.1 else 0, "1", 15]
        case["terrain"][t] = b0 & 0x0F
    start = rng.choice(inside)
    steps = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2))
    near = [t for t in inside if t != start and abs(t[0] - start[0]) + abs(t[1] - start[1]) <= 8]
    units = []

    def put(at, owner, count):
        for _ in range(count):
            if len(units) < 13:
                units.append({"type": rng.choice(LAND), "owner": owner, "at": at, "orders": 0xFF,
                              "spent": 0, "counter": 0, "damage": 0, "veteran": 0})

    beside = [((start[0] + dx) % 20, start[1] + dy) for dx, dy in steps
              if 1 <= start[1] + dy <= 18]
    own = list(dict.fromkeys(  # a stack right beside the start, then others near it
        rng.sample(beside, rng.choice((1, 2))) + rng.sample(near, min(len(near), rng.randrange(1, 5)))))
    for t in own:
        put(t, civ, rng.choice((1, 1, 2, 3)))
    others = [c for c in range(1, 8) if c != civ]
    around = sorted({((t[0] + dx) % 20, t[1] + dy) for t in own for dx, dy in steps
                     if 1 <= t[1] + dy <= 18} - set(own) - {start})
    around = [t for t in around if t in set(tiles)]
    first = [t for t in around if any(((own[0][0] + dx) % 20, own[0][1] + dy) == t
                                      for dx, dy in steps)]
    for t in list(dict.fromkeys(rng.sample(first, min(len(first), rng.choice((1, 1, 2))))
                                + rng.sample(around, min(len(around), rng.randrange(0, 3))))):
        put(t, rng.choice(others), 1)
    for u in units:
        case["tile"][u["at"]][4] = u["owner"]
    for f in others:
        if rng.random() < 0.7:
            case["treaties"][(civ, f)] = rng.choice((0, 8, 4, 8 | 4, 2, 0x2000))
    case["humans"] = rng.choice((0, 0, 0, 1 << civ)) & 0xFF
    for t in LAND:
        case["roles"][t] = (rng.choice((1, 1, 2)),) + case["roles"][t][1:]
    order = list(range(len(units)))
    rng.shuffle(order)
    order.remove(0)
    order.insert(rng.randrange(len(order) + 1), 0)
    for slot, u in zip(rng.sample(range(2, au.SLOTS), len(units)), units):
        u["slot"] = slot
    case["units"] = units
    case["placement"] = [units[i]["slot"] for i in order]
    far = [t for t in tiles if abs(t[0] - start[0]) + abs(t[1] - start[1]) >= 6]
    case["target"] = rng.choice(far)
    case["queries"] = [{"at": rng.choice([start] + own) if index else start,
                        "type": rng.choice(LAND), "civ": civ, "budget": rng.choice((60, 100, 999)),
                        "a": int(rng.random() < 0.15), "b": int(rng.random() < 0.05),
                        "target": case["target"]} for index in range(rng.choice((1, 2, 2)))]
    # The same column, two rows on: not the same destination, though the cost
    # map of the island is mostly non-zero there.
    tx, ty = case["target"]
    if 1 <= ty + 2 <= 18:
        case["queries"].append(dict(case["queries"][0], target=(tx, ty + 2)))
    return case


def duel_case(rng):
    """Two routes of equal length that only the exact charges tell apart.

    The land is six tiles on an ocean: the start, two tiles beside it (A, the
    lower-numbered step, and B), one further on each side and the target, so the
    first step is A or B and nothing else. Two kinds:

    * *own tile*: A carries the mover's own stack beside a foreign one (the
      own-tile charge, 16 in the flood and 8 in the first-step choice), B a
      resource (a type with flag 0x20 pays 12). A and B tie exactly at 8 and A
      wins by being first; any other charge loses it. A second query with the
      steps counted hits the cache: its choice takes the lower cost alone, so B.
      A third, for the same column two rows on, floods again.
    * *treaty*: A is foreign territory at peace (12), B a resource (12), steps
      counted: A and B tie in cost and A wins by being first, unless the
      first-step choice adds A's treaty charge, which counting steps skips.
    """
    case = random_case(rng)
    tiles = list(sea.tiles_on_map())
    civ, foreign = rng.sample(range(1, 8), 2)
    start = rng.choice([t for t in tiles if t[0] <= 12 and 4 <= t[1] <= 15])
    own_tile = rng.random() < 0.5
    at = lambda dx, dy: ((start[0] + dx) % 20, start[1] + dy)  # noqa: E731
    land = {start, at(1, -1), at(1, 1), at(3, -1), at(3, 1), at(4, 0)}
    for t in tiles:
        terrain = 0 if t in land else au.OCEAN
        case["tile"][t] = [terrain, 0, 0, "1" if t in land else "0", 15]
        case["terrain"][t] = terrain
    first, other = at(1, -1), at(1, 1)
    case["target"] = at(4, 0)
    units = []
    if own_tile:
        units.append({"type": 22, "owner": civ, "at": first})
        units.append({"type": 20, "owner": foreign, "at": (first[0], first[1] - 2)})
    else:
        units.append({"type": 20, "owner": foreign, "at": at(3, 3)})
        case["tile"][first][2] = foreign
        case["treaties"][(civ, foreign)] = 4
    for u in units:
        u.update({"orders": 0xFF, "spent": 0, "counter": 0, "damage": 0, "veteran": 0})
        case["tile"][u["at"]][4] = u["owner"]
    case["tile"][other][0] |= 0x40
    case["humans"] = 0
    for t in (20, 22):
        case["roles"][t] = (rng.choice((1, 2, 3)), 0x20, None, 0)
    order = list(range(len(units)))
    rng.shuffle(order)
    order.remove(0)
    order.insert(rng.randrange(len(order) + 1), 0)
    for slot, u in zip(rng.sample(range(2, au.SLOTS), len(units)), units):
        u["slot"] = slot
    case["units"] = units
    case["placement"] = [units[i]["slot"] for i in order]
    query = {"at": start, "type": 22, "civ": civ, "budget": 999, "a": int(not own_tile), "b": 0,
             "target": case["target"]}
    # A third query asks for a tile in the same column two rows on: the same x,
    # not the same destination, so the cost map is flooded again.
    case["queries"] = [query] + (
        [dict(query, a=1), dict(query, target=(case["target"][0], case["target"][1] + 2))]
        if own_tile else [])
    return case


def prepare(o, case):
    """The harness world plus this probe's tile bytes and type records."""
    ap.setup(o, case)
    for t, (b0, b1, site, lm, owner) in case["tile"].items():
        base = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(base, b0, "<B")
        o.w(base + 1, o.r(base + 1, "<B") | b1, "<B")
        o.w(base + 2, site << 5, "<B")
        o.w(base + 3, LANDMASS[lm], "<B")
        o.w(base + 5, (owner << 4) | (o.r(base + 5, "<B") & 0x0F), "<B")
    for t in range(0, 11):
        o.w(LANDING + 24 * t, 0, "<b")
    o.w(LANDING + 24 * au.OCEAN, -2, "<b")
    for lm in range(5):
        o.w(RESTRICTED + 40 * lm, 1 if case["restricted"] and lm == 4 else 0, "<h")
    for typ, (role, flags, move, adv) in case["roles"].items():
        base = au.TYPES + 40 * typ
        o.w(base + 4, (o.r(base + 4, "<I") & ~0x220) | flags, "<I")
        o.w(base + 0x12, role, "<B")
        if move is not None:
            o.w(base + 0x0A, move, "<B")
        o.w(base + 0x24, adv, "<B")
    o.w(DEBUG, 0, "<i")
    o.w(CACHE_X, -1, "<i")
    o.w(CACHE_Y, -1, "<i")
    o.cpu.mem_write(COSTS, bytes(4 * CELLS))


def digest(o):
    raw = bytes(o.cpu.mem_read(COSTS, 4 * CELLS))
    cells = struct.unpack(f"<{CELLS}i", raw)
    return sum(1 for c in cells if c), f"{zlib.crc32(raw):08x}"


def run_case(o, case):
    prepare(o, case)
    results = []
    for q in case["queries"]:
        o.w(GLOBAL_TYPE, q["type"], "<i")
        o.w(GLOBAL_CIV, q["civ"], "<i")
        o.w(GLOBAL_TARGET[0], q["target"][0], "<i")
        o.w(GLOBAL_TARGET[1], q["target"][1], "<i")
        o.w(FLAG_A, q["a"], "<i")
        o.w(FLAG_B, q["b"], "<i")
        o.flooded, o.pops, o.full = False, 0, False
        answer = o.call(SEARCH, q["at"][0], q["at"][1], q["budget"])
        count, crc = digest(o)
        results.append((answer, int(o.flooded), count, crc))
        o.stats.append((o.pops, o.full))
    return encode(case, results), results


def encode(case, results):
    tiles = "".join(f"{b0:02x}{b1:02x}{site}{lm}{owner:x}"
                    for t in sea.tiles_on_map() for b0, b1, site, lm, owner in [case["tile"][t]])
    units = "+".join(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]}"
                     for u in case["units"]) or "-"
    types = "+".join(f"{t},{flags:#x},{role},{'-' if move is None else move},{adv:#x}"
                     for t, (role, flags, move, adv) in sorted(case["roles"].items()))
    treaties = "+".join(f"{a}>{b}:{w:#x}" for (a, b), w in sorted(case["treaties"].items())) or "-"
    queries = "+".join(f"{q['at'][0]},{q['at'][1]},{q['type']},{q['civ']},{q['budget']},"
                       f"{q['a']}{q['b']},{q['target'][0]},{q['target'][1]}"
                       for q in case["queries"])
    out = "+".join(f"{a},{f},{n},{crc}" for a, f, n, crc in results)
    return " ".join(map(str, [
        f"{case['target'][0]},{case['target'][1]}", f"{case['humans']},{int(case['restricted'])}",
        types, treaties, units, tiles, queries, "->", out]))


HEADER = (
    "# route search 0x48c9c5: first_target_x,first_target_y human_mask,restricted_landmass_4(table word "
    "0x61bcac+4*40 = 1) types(type,flags_0x20_0x200_bits,role_0x12,move_byte_0x0a(-: as built),"
    "advanced_flag_0x24; for 20..23 30..32 40) treaties(civ>civ:word) units(slot,type,owner,x,y) "
    "tiles(per tile in map order: 7 hex chars = terrain/river 0x80/special 0x40 byte, flag "
    "byte +1, site (byte +2 >> 5), landmass char (0 1 2 3 4, f = 0x3f), owner nibble) "
    "queries(start_x,start_y,type,civ(-1 none),budget,flag_5d584c+flag_5d5854,target_x,target_y; "
    "one to three, the cache carried between them) -> answers(direction or -1,flooded "
    "(0 = cache hit),cost_map_nonzero_cells,cost_map_crc32)\n")


def run(binary, count, seed=5620):
    o = Original(binary)
    rng = random.Random(seed)
    # Two contexts in eight are stress maps (the only way to wrap the ring), one
    # in four a crowd (the own-tile charge and its neighbours), one in eight a duel
    # (two first steps that only the exact charges tell apart).
    make = {7: stress_case, 6: stress_case, 3: crowd_case, 5: crowd_case, 1: duel_case}
    results = [run_case(o, make.get(n % 8, random_case)(rng)) for n in range(count)]
    return results, o.stats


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
    results, stats = run(binary, args.cases)
    text = HEADER + "\n".join(line for line, _ in results) + "\n"
    answers, floods, hits = {}, 0, 0
    for _, res in results:
        for answer, flooded, *_ in res:
            answers[str(answer)] = answers.get(str(answer), 0) + 1
            floods += flooded
            hits += 1 - flooded
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x48c9c5 (route search), tile accessors, wrap/distance helpers, stack "
                    "walkers, CRT memset",
        "replacement_callees": {"UI": "as tools/airlift_paradrop_check.py; the debug drawing at "
                                       "the end of the search is off (0x5d5858 = 0)"},
        "cases": len(results),
        "queries": floods + hits,
        "floods": floods,
        "cache_hits": hits,
        "ring_wraps": sum(1 for pops, _ in stats if pops >= 2304),
        "queue_full": sum(1 for _, full in stats if full),
        "most_pops": max(pops for pops, _ in stats),
        "answers": dict(sorted(answers.items())),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "queries", "floods", "cache_hits",
                                             "ring_wraps", "queue_full", "most_pops",
                                             "answers", "vectors_sha256")}))


if __name__ == "__main__":
    main()
