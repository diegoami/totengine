#!/usr/bin/env python3
"""Which units a person's Go To goes round in the original (#803).

The route search under a person's Go To reads two things of a tile: its unit bit (byte +1, bit 0) and its
owner nibble (0x57054f). This probe asks whether they are right after ordinary moves, and what the walk then
is. On synthetic 50 x 34 worlds (the harness of tools/goto_loop_check.py) with walls of ocean and gaps in
them, units of the person and of three other civs (at war, at peace, allied) stand about the gaps:

1. each makes a few ordinary steps through the whole move routine 0x54c69b(unit, direction, 3); after every
   step the unit bit and the owner of all 850 tiles are compared with the unit records;
2. the person's turn 0x47355b runs; when the walker waits for orders the person gives it a Go To (the orders
   and the goal are written at the message pump), and the turn goes on until the unit waits again or is
   spent. Up to three turns, on the standing order or, when the walk was stopped, on a new one. The search's cost map
   is emptied before each turn, which is how the engine starts a walk (the original keeps one map for the
   whole game, and the next search for another goal empties it).

In half of the worlds the person has never seen a tile (byte +4 has no bit of the person): the search asks
the map itself, not the person's knowledge.

Replaced: what tools/goto_loop_check.py replaces, the talk of two civs that meet (0x526aca) and drawing.

  python3 tools/goto_units_check.py --vectors docs/evidence/goto-units-vectors.txt --report docs/evidence/goto-units.json
  python3 tools/goto_units_check.py --check      # run again and compare with the stored files

The vectors hold synthetic maps and numbers only.
"""
import argparse
import collections
import hashlib
import json
import multiprocessing
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import goto_loop_check as gl  # noqa: E402
import pathfinder_check as pf  # noqa: E402
import region_check as rg  # noqa: E402
import sea_transport_check as sea  # noqa: E402

W, H = gl.W, gl.H
ROOT = Path(__file__).resolve().parent.parent / "docs" / "evidence"
VECTORS, REPORT = ROOT / "goto-units-vectors.txt", ROOT / "goto-units.json"
ME, ENEMY, PEACE, ALLY = 1, 2, 3, 4
WORDS = {ENEMY: 0x2001, PEACE: 0x2005, ALLY: 0x2009}
WALKER, TURNS, MOVE = 3, 3, 0x54C69B
ON_A_MAP = 25                                       # cases that share a map, whose region maps are built once
FORTIFIED = 2
DRAWING = (0x526ACA, 0x45A815, 0x468ADE, 0x467D9D)
REFRESH = 0x41F704                                   # a unit looks about, and those it meets wake: here the original's


class Original(gl.Original):
    def __init__(self, binary):
        # The harness calls this one an animation and leaves it out.
        kept = sea.STUBS.pop(REFRESH, None)
        super().__init__(binary)
        if kept is not None:
            sea.STUBS[REFRESH] = kept
        from unicorn import UC_HOOK_CODE
        for address in DRAWING:
            self.cpu.hook_add(UC_HOOK_CODE, self._quiet, begin=address, end=address)
        self.cpu.ctl_flush_tb()
        self.goal = None

    def _pump(self, cpu, address, _size, _):
        """The unit waits: the person gives the Go To once a turn, then ends the turn."""
        if address == gl.PUMP and self.goal and self.r(sea.ACTIVE, "<h") == WALKER:
            give(self, self.goal)
            self.goal = None
            self._return(cpu, 0)
        else:
            super()._pump(cpu, address, _size, _)


def give(o, goal):
    record = au.UNITS + 40 * WALKER
    for offset, value, form in ((0x11, 0x0C, "<B"), (0x14, goal[0], "<h"), (0x16, goal[1], "<h")):
        o.w(record + offset, value, form)


def random_map(rng):
    """Grassland, hills and roads, cut by walls of ocean two tiles thick with narrow gaps."""
    text = {t: rng.choices("ghrso", (62, 15, 13, 4, 6))[0] for t in sea.tiles_on_map()}
    gaps = []
    for at in range(rng.randrange(5, 9), W - 4, rng.randrange(6, 10)):
        open_rows = sorted(rng.sample(range(3, H - 4), rng.choice((1, 2, 2, 3))))
        for x, y in text:
            if at <= x <= at + 2:
                near = [r for r in open_rows if r <= y <= r + 1]
                text[(x, y)] = "g" if near else "o"
                if near:
                    gaps.append((x, y))
    return text, gaps


def random_case(number):
    rng = random.Random("goto units %d" % number)
    text, gaps = random_map(random.Random("goto units map %d" % (number // ON_A_MAP)))
    land = [t for t in text if text[t] != "o" and 3 <= t[0] <= W - 4 and 3 <= t[1] <= H - 4]
    at = rng.choice(land)
    pool = [t for t in land if 5 <= rg.gs_dist(t, at) <= 21] or [t for t in land if t != at]
    units, held = [(at, ME)], {at: ME}
    for _ in range(rng.randrange(5, 12)):
        spot = rng.choice(gaps if rng.random() < 0.7 else land)
        near = [t for t in land if rg.gs_dist(t, spot) <= 1 and t not in held]
        if near:
            place, owner = rng.choice(near), rng.choices((ME, ENEMY, PEACE, ALLY), (2, 4, 2, 1))[0]
            units.append((place, owner))
            held[place] = owner
    return {"text": text, "units": units, "goal": rng.choice(pool), "moves": rng.choice((1, 2, 3)), "dark": rng.random() < 0.5,
            "seed": rng.randrange(1 << 31), "rng": rng}


def slot_of(i):
    return WALKER + i


def place_of(o, slot):
    record = au.UNITS + 40 * slot
    return o.r(record, "<h"), o.r(record + 2, "<h")


def prepare(o, case, areas):
    text = case["text"]
    base = rg.world_case(random.Random(1))
    terrain = {t: gl.TILE[c][0] for t, c in text.items()}
    ids = rg.components(terrain, list(sea.tiles_on_map()))
    units = [{"type": 20, "owner": owner, "at": at, "orders": FORTIFIED, "spent": 0, "counter": 0, "damage": 0,
              "veteran": 0, "slot": slot_of(i)} for i, (at, owner) in enumerate(case["units"])]
    held = dict(case["units"])
    treaties = {pair: word for other, word in WORDS.items() for pair in ((ME, other), (other, ME))}
    treaties.update({(a, b): 0x2001 for a in WORDS for b in WORDS if a != b})
    base.update(terrain=terrain, units=units, placement=[u["slot"] for u in units], humans=1 << ME, treaties=treaties,
                tile={t: [*gl.TILE[c], 0, ids[t], held.get(t, 15)] for t, c in text.items()},
                roles={t: (0, 0, 3 * case["moves"] if t == 20 else None, 0) for t in base["roles"]},
                zoc={t: 0 for t in base["zoc"]})
    rg.prepare(o, base)
    if case["dark"]:
        for t in text:
            address = sea.TILE_BASE + sea.stored(*t) * 6 + 4
            o.w(address, o.r(address, "<B") & ~(1 << ME), "<B")
    rg.globals_for(o, 20, -1)
    if not areas:
        o.call(rg.BUILD)
        areas.update({area: bytes(o.cpu.mem_read(area, rg.CW * rg.CH)) for area in rg.AREAS.values()})
    for area, content in areas.items():
        o.cpu.mem_write(area, content)
    for address, value in ((gl.GAME_ON, 1), (gl.TUTORIAL, 0), (gl.NETWORK, 0)):
        o.w(address, value, "<B")
    o.w(gl.LOCAL, ME, "<i")
    o.w(gl.MODE, 1, "<i")
    o.seed = case["seed"]


def wrong_tiles(o, case):
    """Tiles whose unit bit is not that a live unit stands there, or whose owner nibble is not that unit's."""
    held = {place_of(o, slot_of(i)): owner for i, (_at, owner) in enumerate(case["units"])}
    tiles = bytes(o.cpu.mem_read(sea.TILE_BASE, W // 2 * H * 6))
    wrong = 0
    for t in case["text"]:
        at = 6 * sea.stored(*t)
        wrong += bool(tiles[at + 1] & 1) != (t in held) or t in held and tiles[at + 5] >> 4 != held[t]
    return wrong


def ordinary_steps(o, case):
    """The units step about, never onto another civ's unit, the ocean or the goal. A computer civ's unit makes
    no step that only it is refused: straight back, or onto an own unit (tools/movement_step_check.py)."""
    rng, steps, wrong = case["rng"], [], 0
    for i, (_at, owner) in list(enumerate(case["units"]))[1:]:
        slot, last = slot_of(i), None
        for _ in range(rng.choice((0, 1, 1, 2, 3))):
            x, y = place_of(o, slot)
            held = {place_of(o, slot_of(j)): civ for j, (_, civ) in enumerate(case["units"])}
            ways = [d for d in range(8) for t in [((x + sea.DX[d]) % W, y + sea.DY[d])]
                    if case["text"].get(t, "o") != "o" and held.get(t, owner) == owner and t != case["goal"]
                    and (owner == ME or t not in held and d ^ 4 != last)]
            if not ways or o.r(au.UNITS + 40 * slot + 0x0A, "<B") >= 3 * case["moves"]:
                break
            d = rng.choice(ways)
            o.w(gl.CURRENT, owner, "<B")
            o.w(sea.ACTIVE, slot, "<h")
            o.call(MOVE, slot, d, 3)
            o.w(au.UNITS + 40 * slot + 0x11, FORTIFIED, "<B")
            steps.append((i, d))
            if place_of(o, slot) != (x, y):
                last = d
            wrong += wrong_tiles(o, case)
    return steps, wrong


def walk(o, case):
    """The person's turns on the order; what each turn's walk was."""
    record, turns, wrong = au.UNITS + 40 * WALKER, [], 0
    for turn in range(TURNS):
        if place_of(o, WALKER) == case["goal"]:
            break
        o.w(pf.CACHE_X, -1, "<i")
        o.w(pf.CACHE_Y, -1, "<i")
        o.cpu.mem_write(pf.COSTS, bytes(4 * pf.CELLS))
        rg.globals_for(o, 20, -1)
        for offset, form in ((0x0A, "<B"), (0x10, "<B")):
            o.w(record + offset, 0, form)
        o.w(record + 0x0D, -1, "<b")
        standing = turn and o.r(record + 0x11, "<B") == 0x0C
        if not standing:
            o.w(record + 0x11, 0xFF, "<B")
        o.goal = None if standing else case["goal"]
        o.w(gl.TURN_ON, 1, "<B")
        o.w(gl.CURRENT, ME, "<B")
        o.w(sea.ACTIVE, WALKER, "<h")
        o.start([1])
        o.call(gl.PERSON_TURN)
        assert not o.boxes
        wrong += wrong_tiles(o, case)
        turns.append(("".join(map(str, o.steps)) or "-", "%d,%d" % place_of(o, WALKER), o.r(record + 0x0A, "<B"), "%x" % o.r(record + 0x11, "<B")))
    return turns, wrong


def run_case(o, number, areas):
    case = random_case(number)
    prepare(o, case, areas)
    steps, wrong = ordinary_steps(o, case)
    after = ["%d,%d" % place_of(o, slot_of(i)) for i in range(len(case["units"]))]
    turns, more = walk(o, case)
    ground = "map " + "".join(case["text"][t] for t in sea.tiles_on_map())
    line = " ".join(map(str, [
        "+".join("%d,%d,%d" % (*at, owner) for at, owner in case["units"]),
        "%d,%d" % case["goal"], case["moves"], int(case["dark"]), case["seed"], "+".join("%d,%d" % s for s in steps) or "-",
        "+".join(after), "+".join(",".join(map(str, t)) for t in turns), o.seed]))
    facts = {"steps": len(steps), "wrong": wrong + more, "walk steps": sum(len(t[0]) for t in turns if t[0] != "-"),
             "turns": len(turns), "arrived": turns[-1][1] == "%d,%d" % case["goal"], "dark": case["dark"]}
    return ground, line, facts


HEADER = """# tools/goto_units_check.py: a person's Go To among units that made ordinary steps first (0x54c69b, then the person's turn 0x47355b).
# map tiles(50 x 34, rows of x = y%2, y%2+2, ..; g grassland, h hills, r s the same with a road, o ocean)
# then the walks on it, one a line: units(x,y,owner before the steps; the first is the walker of civ 1, civ 2 at war, 3 at peace, 4 allied) goal moves dark(the person has seen nothing) seed
# steps(unit,direction in order) -> places(of all units after the steps) turns(steps,x,y,spent,orders of each turn of the walk) seed
"""


def work(numbers):
    o = Original(gl.binary())
    maps = collections.defaultdict(dict)
    return [(n, *run_case(o, n, maps[n // ON_A_MAP])) for n in numbers]


def build(count):
    parts = max(1, min(os.cpu_count() or 1, 8))
    with multiprocessing.Pool(parts) as pool:
        done = sorted(r for part in pool.map(work, [[n for n in range(count) if n // ON_A_MAP % parts == i] for i in range(parts)]) for r in part)
    text = HEADER + "\n".join(ground + "\n" + line if n % ON_A_MAP == 0 else line for n, ground, line, _ in done) + "\n"
    totals = collections.Counter()
    for *_, facts in done:
        totals["walks"] += 1
        for name, value in facts.items():
            totals[name] += value
    report = {
        "command": "python3 tools/goto_units_check.py --check", "source": "native probe",
        "binary_sha256": hashlib.sha256(gl.binary()).hexdigest(), "edition": "ToT 1.1 (civ2.bak, unpatched)",
        "routines": {"move": "0x54c69b", "person's turn": "0x47355b", "Go To step": "0x4a3369", "step finder": "0x48e615",
                     "route search": "0x48c9c5", "units on a tile": "0x57054f"},
        "replaced": {" ".join(hex(a) for a in DRAWING): "talk of civs that meet, sound, drawing: answer 0", "others": "as docs/evidence/goto-loop.json"},
        "walks": totals["walks"], "in the dark": totals["dark"], "ordinary steps before them": totals["steps"],
        "tiles whose unit bit or owner was wrong after a step or a walk": totals["wrong"],
        "steps of the walks": totals["walk steps"], "turns": totals["turns"], "arrived": totals["arrived"],
        "not_reached": ["cities", "attacks and losses (the unit bit after a removal: tools/unit_loss_check.py)", "ships and aircraft", "goals 23 steps away or more", "a cost map kept from an earlier search for the same goal"],
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    return text, json.dumps(report, indent=1) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--report", type=Path)
    parser.add_argument("--cases", type=int, default=1000)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    text, report = build(args.cases)
    for path, content in ((args.vectors, text), (args.report, report)):
        if path:
            path.write_text(content)
    print(report)
    if args.check:
        same = [VECTORS.read_text() == text, REPORT.read_text() == report]
        print("ok" if all(same) else "FAIL", same)
        return 0 if all(same) else 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
