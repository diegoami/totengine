#!/usr/bin/env python3
"""The original's post-victory reinforcement (#564, ninth slice).

Executes the unpatched civ2.bak routine 0x540f35(civ, x, y) under Unicorn on
synthetic contexts, on the harness and 20x20 wrapping map of
tools/airlift_paradrop_check.py. The routine is called twice by the battle
routine 0x541425 (not only after a nuke): at the end of the attack of an AI
civ's unit, at the tile `(x, y)` that attack took or cleared, the attacker's
civ `civ` calls its units up:

* first pass, the paratroopers: the first live unit of `civ` on the current
  map (slot order) whose type has the paratrooper flag (type byte +5 bit 0),
  standing on a tile whose flag byte +1 has `& 0xC2 == 2` that has an owner
  (0x57042e), that has spent no movement or has the record flag 0x100 set,
  that has not dropped this turn (record flag 0x10) and is within the
  paradrop range (@COSMIC row 19) of `(x, y)` drops there with the executor
  0x4a9014(unit, x, y) and the routine ends: one drop, nothing else;
* second pass, with no such paratrooper: every live unit on the current map
  that belongs to `civ`, or to an ally of `civ` (word & 8 of `civ`'s diplomacy
  row, owner not human, owner not the owner of the tile at `(x, y)`, 0x570169),
  and whose type is a land type (type byte +9 = 0) with an attack strength
  (+0x0c) and a Moves left (0x568f99) that is not 0, that is not a role 1
  unit (+0x12) standing on a city tile (0x57042e >= 0), at most 6 tiles from
  `(x, y)` (0x566c40) and on its landmass (0x5701d1), asks the pathfinder
  0x48c9c5(unit x, unit y, 2 * Moves left) for a route to `(x, y)` (the globals
  0x5d5850, 0x5d5848, 0x628bc0 and 0x628bc4 hold the unit's civ and type and
  the target); an answer above 0 and not 8 gives the unit the Go To order:
  orders (+0x11) 0x0c, destination (+0x14, +0x16) `(x, y)` and mission byte
  (+0x0e) 0x4b. Other answers leave the unit alone.

Original callees execute unchanged: the loops, the tile accessors 0x57042e,
0x570169 and 0x5701d1, the unit's Moves left 0x568f99 with its allowance
0x568da2 and the distance 0x566c40. Replaced callees (declared in the report):
the pathfinder 0x48c9c5 (not ported: it returns the case's answer to each call
in order and records its arguments and the four globals), the paradrop
executor 0x4a9014 (recorded; tools/airlift_paradrop_check.py runs it) and the
harness's UI/animation stubs. The vectors hold synthetic maps and numbers
only.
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
import sea_transport_check as sea  # noqa: E402

ROUTINE, PATHFINDER, EXECUTOR = 0x540F35, 0x48C9C5, ap.EXECUTOR
GLOBALS = (0x5D5850, 0x5D5848, 0x628BC0, 0x628BC4)
PARATROOPER = ap.PARATROOPER
ALLIANCE, WAR = 8, 0x2000
CITY = 0x02
LAND_TYPES = (20, 21, 22, 23)
ANSWERS = (-1, 0, 0, 1, 2, 3, 5, 8, 8, 12)


class Original(ap.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.answers = []
        self.calls = []
        self.drop = None
        self.cpu.hook_add(UC_HOOK_CODE, self._path, begin=PATHFINDER, end=PATHFINDER)
        self.cpu.hook_add(UC_HOOK_CODE, self._drop, begin=EXECUTOR, end=EXECUTOR)

    def _path(self, cpu, _address, _size, _):
        x, y, budget = (self._arg(cpu, n) for n in (1, 2, 3))
        n = len(self.calls)
        answer = self.answers[n] if n < len(self.answers) else 0
        globals_ = ",".join(str(self.r(a, "<i")) for a in GLOBALS)
        self.calls.append(f"{x},{y},{budget},{globals_}={answer}")
        self._return(cpu, answer)

    def _drop(self, cpu, _address, _size, _):
        self.drop = tuple(self._arg(cpu, n) for n in (1, 2, 3))
        self._return(cpu, 0)


def distance(a, b):
    dx = abs(a[0] - b[0])
    if dx > 10:
        dx = 20 - dx
    return (dx + abs(a[1] - b[1])) >> 1


def random_case(rng):
    tiles = list(sea.tiles_on_map())
    terrain = {t: (rng.randrange(10) if rng.random() < 0.75 else au.OCEAN) for t in tiles}
    landmass = {t: (0 if terrain[t] == au.OCEAN else rng.choice((1, 1, 1, 2))) for t in tiles}
    civ = rng.randrange(1, 8)
    others = [c for c in range(1, 8) if c != civ]
    target = rng.choice(tiles)
    # Units stay off the map's edge rows and last column: the harness's setup
    # looks one step away from the first unit.
    inside = [t for t in tiles if t[0] <= 18 and 1 <= t[1] <= 18]
    near = [t for t in inside if distance(t, target) <= 8]
    close = [t for t in inside if distance(t, target) <= 6]
    reach = rng.choice((3, 4, 5, 10))
    units = []

    def unit(typ, owner, at, orders=0xFF, spent=0, damage=0):
        if len(units) < 13 and all(k["owner"] == owner for k in units if k["at"] == at):
            units.append({"type": typ, "owner": owner, "at": at, "orders": orders,
                          "spent": spent, "counter": 0, "damage": damage, "veteran": 0,
                          "flags": 0})

    kinds = ("para", "para", "land", "land", "land", "land", "land", "ship", "air")
    for _ in range(rng.choice((1, 2, 3, 4, 5, 6, 8, 11))):
        kind = rng.choice(kinds)
        typ = {"para": PARATROOPER, "land": rng.choice(LAND_TYPES[:3]),
               "ship": rng.choice(au.SHIPS), "air": rng.choice(au.AIR)}[kind]
        owner = civ if rng.random() < 0.5 else rng.choice(others)
        pool = close if rng.random() < 0.8 else near
        spent = rng.choice((0, 0, 0, 0, 1, 3))
        unit(typ, owner, rng.choice(pool), rng.choice((0xFF, 0xFF, 3, 2, 1)), spent,
             rng.choice((0, 0, 0, 0, 1, 2)))
    if not units:
        unit(PARATROOPER, civ, rng.choice(close))
    for u in units:
        u["flags"] = (0x100 if rng.random() < 0.3 else 0) | (0x10 if rng.random() < 0.15 else 0)
    humans = rng.choice((0, 0, 2, 6, 0x0A, 0x0E, 0x1E, 0x7E)) & ~(1 << civ) & 0xFF
    treaties = {}
    for c in others:
        word = rng.choice((0, 0, ALLIANCE, ALLIANCE, ALLIANCE | 0x10, 4, WAR, WAR | ALLIANCE))
        treaties[(civ, c)] = word
    # Tiles: the units' tiles and the target. A city tile gets its flag, owner and landmass.
    spots = sorted({u["at"] for u in units} | {target}, key=lambda t: (t[1], t[0]))
    extra = {}
    for t in spots:
        bits = rng.choice((0, 0, CITY, CITY, CITY, CITY | 0x20, CITY | 0x40, CITY | 0x80,
                           0x40, 0x10, 0x20))
        owner = rng.choice([civ, civ, *others, 15])
        extra[t] = (bits, owner)
    roles = {t: (rng.choice((0, 1, 1, 1, 1, 2, 3, 4, 5)), rng.choice((0, 1, 2, 4, 6)))
             for t in LAND_TYPES}
    # A paratrooper is dropped in many contexts: make their tiles cities of the civ.
    for u in units:
        if u["type"] == PARATROOPER and u["owner"] == civ and rng.random() < 0.65:
            extra[u["at"]] = (CITY, civ if rng.random() < 0.9 else 15)
    order = list(range(len(units)))
    rng.shuffle(order)
    order.remove(0)
    order.insert(rng.randrange(len(order) + 1), 0)
    for slot, u in zip(rng.sample(range(2, au.SLOTS), len(units)), units):
        u["slot"] = slot
    return {
        "kind": "reinforce", "variant": "", "terrain": terrain, "units": units, "cities": [],
        "seed": rng.randrange(1 << 31), "difficulty": rng.randrange(6), "humans": humans,
        "net": 1, "range": reach, "treaties": treaties, "verdict": 0, "answer": 0, "pick": -1,
        "target": target, "origin_flags": 0, "civ": civ, "landmass": landmass,
        "extra": extra, "roles": roles, "spots": spots,
        "answers": [rng.choice(ANSWERS) for _ in range(14)],
        "placement": [units[i]["slot"] for i in order],
    }


def prepare(o, case):
    """The harness world plus this probe's tile bytes, type bytes and unit flags."""
    ap.setup(o, case)
    for t in sea.tiles_on_map():
        o.w(sea.TILE_BASE + sea.stored(*t) * 6 + 3, case["landmass"][t], "<B")
    for t, (bits, owner) in case["extra"].items():
        base = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(base + 1, o.r(base + 1, "<B") | bits, "<B")
        o.w(base + 5, (owner << 4) | (o.r(base + 5, "<B") & 0x0F), "<B")
    for typ, (role, attack) in case["roles"].items():
        o.w(au.TYPES + 40 * typ + 0x12, role, "<B")
        o.w(au.TYPES + 40 * typ + 0x0C, attack, "<B")
    for u in case["units"]:
        base = au.UNITS + 40 * u["slot"]
        o.w(base + 6, o.r(base + 6, "<H") | u["flags"], "<H")
    o.answers, o.calls, o.drop = case["answers"], [], None


def tile_state(o, t):
    base = sea.TILE_BASE + sea.stored(*t) * 6
    return o.r(base + 1, "<B"), o.r(base + 5, "<B") >> 4, o.r(base + 3, "<B")


def unit_state(o, slot):
    base = au.UNITS + 40 * slot
    return (slot, o.r(base + 0x11, "<B"), o.r(base + 0x14, "<h"), o.r(base + 0x16, "<h"),
            o.r(base + 0x0E, "<B"))


def run_case(o, case):
    prepare(o, case)
    tiles = [tile_state(o, t) for t in case["spots"]]
    civ, target = case["civ"], case["target"]
    o.call(ROUTINE, civ, *target)
    after = [unit_state(o, u["slot"]) for u in case["units"]]
    return encode(case, tiles, o.drop, o.calls, after), o.drop, o.calls, after


def joined(values):
    return "+".join(map(str, values)) or "-"


def encode(case, tiles, drop, calls, after):
    units = joined(f"{u['slot']},{u['type']},{u['owner']},{u['at'][0]},{u['at'][1]},{u['orders']},"
                   f"{u['spent']},{u['damage']},{u['flags']:#x}" for u in case["units"])
    spots = joined(f"{t[0]},{t[1]},{f:#x},{owner},{lm}" for t, (f, owner, lm)
                   in zip(case["spots"], tiles))
    roles = joined(f"{t},{r},{a}" for t, (r, a) in sorted(case["roles"].items()))
    treaties = joined(f"{a}>{b}:{w:#x}" for (a, b), w in sorted(case["treaties"].items()))
    result = (f"drop:{drop[0]},{drop[1]},{drop[2]}" if drop else "none")
    states = joined(",".join(map(str, s)) for s in after)
    return " ".join(map(str, [
        case["civ"], f"{case['target'][0]},{case['target'][1]}",
        f"{case['humans']},{case['range']}", roles, treaties, units, spots,
        ",".join(map(str, case["answers"])), "->", result, joined(calls), states]))


HEADER = (
    "# reinforcement 0x540f35: civ target_x,target_y human_mask,paradrop_range "
    "land_types(type,role_byte_0x12,attack_byte_0x0c; the probe's land types 20..23 get these) "
    "treaties(civ>civ:word; the civ's row) units(slot,type,owner,x,y,orders,spent,damage,"
    "flags_word_bits_0x100_0x10_set) tiles(x,y,flag_byte_1,owner_nibble(15 none),landmass_byte_3; "
    "every unit tile and the target) path_answers(to the calls in order; 0 once the list ends) "
    "-> result(drop:slot,x,y | none) path_calls(x,y,budget,civ_global,type_global,target_x,"
    "target_y=answer) units_after(slot,orders,goto_x,goto_y,mission_byte_0x0e)\n")


def run(binary, count, seed=5649):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=2000, help="contexts")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    results = run(binary, args.cases)
    lines = [line for line, *_ in results]
    text = HEADER + "\n".join(lines) + "\n"
    drops = sum(1 for _, drop, _, _ in results if drop)
    ordered = sum(1 for _, _, _, after in results if any(s[4] == 0x4B for s in after))
    answers = {}
    for _, _, calls, _ in results:
        for call in calls:
            a = call.split("=")[1]
            key = "route" if int(a) > 0 and int(a) != 8 else a
            answers[key] = answers.get(key, 0) + 1
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": "0x540f35 (reinforcement; called twice by the battle routine 0x541425), "
                    "0x57042e/0x570169/0x5701d1 (tile accessors), 0x568f99/0x568da2 (Moves "
                    "left), 0x566c40 (distance)",
        "replacement_callees": {
            "0x48c9c5": "the pathfinder, not ported: returns the case's answer to each call in "
                        "order, records its arguments and the globals 0x5d5850/0x5d5848/"
                        "0x628bc0/0x628bc4",
            "0x4a9014": "the paradrop executor: recorded (its own probe: "
                        "tools/airlift_paradrop_check.py)",
            "UI": "as tools/airlift_paradrop_check.py",
        },
        "cases": len(lines),
        "drops": drops,
        "go_to_orders_cases": ordered,
        "pathfinder_answers": dict(sorted(answers.items())),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"cases": report["cases"], "drops": drops, "go_to_cases": ordered,
                      "answers": report["pathfinder_answers"],
                      "vectors_sha256": report["vectors_sha256"]}))


if __name__ == "__main__":
    main()
