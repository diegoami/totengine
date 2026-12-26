#!/usr/bin/env python3
"""The barbarians' unit AI 0x509a51 (#876), executed whole from the unpatched civ2.bak under Unicorn on a synthetic 20x20
wrapping map: what a barbarian unit does when its turn comes, and when it demands a ransom for a city.

Each context gives the map (terrain, tile bits and owners), the cities, the units with their stacks, the treasuries, the
powers' ranks, the persons and the year, and runs the routine for one barbarian unit. Out come the unit's record, the
treasuries, and every replaced callee in order with its arguments.

Run unchanged: the routine itself, the tile and stack readers, the nearest city 0x42fffc with its distance, the zone test
0x56b307, the city's worth 0x53adc6, the links between maps 0x57393c (there are none), the go-to writers 0x505b1f and
0x505b6f, the wake-up of a ship's passengers 0x505a80 and the end of a unit's movement 0x56cddc.
Replaced and recorded: the draws 0x554aa0 (answered from the case), the removal of a unit (0x56c652, 0x56c376) and of a
stack (0x56ad46), pillage 0x4a35da, the step finder 0x48e615 (answered from the case), the question RANSOMCITY and the
notice BARBARIANSLAND 0x436000 (answered from the case), the look at the unit 0x56aebe, and drawing and text
helpers. Aircraft (0x50b725) and submarines (0x50c6d0) are not run. The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/barbarian_unit_check.py --report docs/evidence/barbarian-unit.json \\
      --vectors docs/evidence/barbarian-unit-vectors.txt --pairs docs/evidence/barbarian-ransom-vectors.txt

--pairs adds 1,000 positions with a ransom, each run twice from the same memory: refused, then paid.
"""
import argparse
import collections
import hashlib
import json
import os
import random
import struct
from pathlib import Path

from map_transit_check import ACTIVE as TILES
from map_transit_check import HEADER, IMPASSABLE, LINK_COUNT, MAPS, TABLE, UNIT_COUNT, UNITS, Machine

ROUTINE = 0x509A51
MOVER, CITY_COUNT, CITIES, TYPES = 0x60764E, 0x607668, 0x5FD150, 0x5F4700
OPTIONS, TURN, YEAR, MODE, ALIVE, HUMANS = 0x607638, 0x607648, 0x60764A, 0x607652, 0x60765A, 0x60765B
RANKS, GOLD, CITY_TALLY, POPULATION, CIV = 0x607772, 0x5F68AA, 0x5F6910, 0x5F6914, 3348
ROAD, REACH = 0x5F5EB8, 0x61BCAF
W, H, OCEAN = 20, 20, 10
DX, DY = (1, 2, 1, 0, -1, -2, -1, 0), (-1, 0, 1, 2, 1, 0, -1, -2)
# type: (domain, moves, attack, defence, hold, role, type byte +0x24)
KINDS = {2: (0, 1, 1, 1, 0, 1, 0), 3: (0, 1, 1, 2, 0, 1, 0), 4: (0, 1, 4, 1, 0, 0, 0), 9: (0, 1, 4, 4, 0, 0, 0),
         15: (0, 2, 2, 1, 0, 0, 0), 19: (0, 2, 6, 3, 0, 0, 0), 23: (0, 2, 5, 1, 0, 0, 8), 24: (0, 2, 5, 1, 0, 0, 0x40),
         46: (0, 2, 0, 0, 0, 6, 0), 32: (2, 3, 1, 1, 2, 4, 0), 35: (2, 5, 2, 2, 4, 4, 0), 36: (2, 5, 4, 2, 0, 2, 0)}
COSTS, TERRAINS = (1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1), 0x5D11F0
FREE = (4, 19)                  # types that ignore zones of control (flag 2 of +4)
STRINGS = {0x5DBEF0: "ransom", 0x5DBEB8: "land"}


class Original(Machine):
    def __init__(self, binary):
        super().__init__(binary)
        self.log, self.draws, self.case = [], [], None
        note = lambda name, n: lambda *_: (self.log.append(":".join([name, *map(str, self.args(n))])), self.back(0))
        self.hook(0x56C652, note("disband", 1))
        self.hook(0x56C376, note("remove", 1))
        self.hook(0x56AD46, note("stack", 1))
        self.hook(0x4A35DA, note("pillage", 2))
        self.hook(0x56AEBE, note("seen", 2))
        self.hook(0x554AA0, lambda *_: self.draw())
        self.hook(0x48E615, lambda *_: (self.log.append("finder"), self.back(self.case["finder"])))
        self.hook(0x436000, lambda *_: self.box())
        self.hook(0x486659, lambda *_: self.back(0))       # 0: the section was found
        self.hook(0x5B3FD0, lambda *_: self.back(17))
        self.hook(0x41B080, lambda *_: (self.log.append(f"amount:{self.args(2)[1]}"), self.back(0)))
        for address in (0x4866DC, 0x40D7E7, 0x467D19, 0x40CEF0, 0x5B3DC0, 0x532E2A, 0x4F0910):
            self.hook(address, lambda *_: self.back(0))
        for address in (0x50B725, 0x50C6D0):
            self.hook(address, lambda _, at, *__: (_ for _ in ()).throw(AssertionError(hex(at))))
        self.seen = set()
        self.cpu.hook_add(self.code, lambda _, at, *__: self.seen.add(at), begin=ROUTINE, end=0x50B724)
        self.cpu.ctl_flush_tb()

    def draw(self):
        lo, hi = self.args(2)
        value = lo + self.case["draws"][len(self.draws) % 64] % (hi - lo + 1)
        self.draws.append(value)
        self.back(value)

    def box(self):
        name = STRINGS[self.args(1)[0]]
        self.log.append(name)
        self.back(self.case["pays"] if name == "ransom" else 0)

    def visit(self, case):
        self.reset()
        self.case, self.log, self.draws = case, [], []
        self.w(HEADER, W, "<h"), self.w(HEADER + 2, H, "<h"), self.w(HEADER + 4, W * H // 2, "<h")
        self.w(TILES, MAPS, "<I"), self.w(TABLE, MAPS, "<I")
        for i, (terrain, bits, mass, owner) in enumerate(case["tiles"]):
            self.cpu.mem_write(MAPS + 6 * i, bytes((terrain, bits, 0, mass, case["known"], owner << 4)))
        for t in range(16):
            self.w(IMPASSABLE + 24 * t, -2 if t in case["barred"] else 0, "<b")
        for t, cost in enumerate(COSTS):
            self.w(TERRAINS + 24 * t, cost, "<b")
        self.w(LINK_COUNT, 0)
        for t, (domain, moves, attack, defence, hold, role, more) in KINDS.items():
            for at, value in ((9, domain), (0xA, 3 * moves), (0xC, attack), (0xD, defence), (0xE, 10), (0x11, hold), (0x12, role),
                              (0x24, more)):
                self.w(TYPES + 40 * t + at, value, "<b")
            self.w(TYPES + 40 * t + 4, 2 if t in FREE else 0)
        stacks = collections.defaultdict(list)
        for slot, u in enumerate(case["units"]):
            stacks[u["at"]].append(slot)
        for slot, u in enumerate(case["units"]):
            row, at = stacks[u["at"]], UNITS + 40 * slot
            k = row.index(slot)
            self.cpu.mem_write(at, struct.pack("<hhhHBBBBBbBBBBhhhhhhi", *u["at"], 0, 0, u["type"], u["owner"], u["spent"], 0, 0,
                                               u["last"], 0, u["wait"], 0, 0, 0, 0, 0, 0, 0, 0, 0))
            self.w(at + 0x11, u["orders"], "<B")
            self.w(at + 0x1A, row[k - 1] if k else -1, "<h"), self.w(at + 0x1C, row[k + 1] if k + 1 < len(row) else -1, "<h")
            self.w(at + 0x1E, 100 + slot)
        self.w(UNIT_COUNT, len(case["units"]), "<h")
        for slot, c in enumerate(case["cities"]):
            at = CITIES + 92 * slot
            self.cpu.mem_write(at, bytes(92))
            self.cpu.mem_write(at, struct.pack("<hhh", *c["at"], 0))
            self.w(at + 0xA, c["owner"], "<b"), self.w(at + 0xB, c["size"], "<b"), self.w(at + 0x56, 500 + slot)
        self.w(CITY_COUNT, len(case["cities"]), "<h")
        for civ in range(8):
            self.w(GOLD + CIV * civ, case["gold"][civ])
            self.w(CITY_TALLY + CIV * civ, case["tally"][civ], "<h")
            self.w(POPULATION + CIV * civ, case["people"][civ], "<h")
            self.w(RANKS + civ, case["ranks"][civ], "<B")
        for lake in range(256):         # which landmass touches which water: a bit for each pair
            self.cpu.mem_write(REACH + 40 * lake, bytes([case["reach"]] * 32) if lake < 8 else bytes(32))
        self.w(OPTIONS, case["options"], "<H"), self.w(TURN, case["turn"], "<h"), self.w(YEAR, case["year"], "<h")
        self.w(MODE, case["mode"], "<B"), self.w(ALIVE, 0xFF, "<B"), self.w(HUMANS, case["humans"], "<B")
        self.w(0x67A6E0, case["viewer"]), self.w(ROAD, 3, "<B")
        self.w(MOVER, case["mover"], "<h")
        answer = self.call(ROUTINE)
        at = UNITS + 40 * case["mover"]
        unit = [self.r(at + 0x11, "<B"), self.r(at + 0xA, "<B"), self.r(at + 0xD, "<b"), self.r(at + 0xE, "<B"), self.r(at + 0xF, "<B"),
                self.r(at + 0x14, "<h"), self.r(at + 0x16, "<h")]
        awake = [s for s, u in enumerate(case["units"]) if u["orders"] == 3 and self.r(UNITS + 40 * s + 0x11, "<B") == 0xFF]
        return answer, unit, [self.r(GOLD + CIV * c) for c in range(8)], awake


def tile(at):
    return at[1] * (W // 2) + at[0] // 2


def around(at):
    return [((at[0] + dx) % W, at[1] + dy) for dx, dy in zip(DX, DY) if 0 <= at[1] + dy < H]


def random_case(rng):
    """A third of the contexts are made for the ransom: a fighting unit on land beside an empty city of a person who can pay."""
    aim = rng.random() < 0.3
    made = None if aim else rng.choice((None, None, "sail", "leader", "raid"))
    ship = made == "sail" or (not aim and made is None and rng.random() < 0.35)
    # A warship without a hold is not among them: it runs 0x50c6d0.
    kind = rng.choice((32, 35, 35) if ship else (46,) if made == "leader" else (4, 15, 19) if made == "raid" else
                      (2, 3, 4, 4, 9, 9, 15, 19, 19, 23, 24, 46))
    sea = rng.choice((0, 0, 0.1, 0.3)) if not ship else rng.choice((0.4, 0.6, 0.8))
    tiles = [[OCEAN if rng.random() < sea else rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 8, 9)), 0, 1, 15] for _ in range(W * H // 2)]
    y = rng.choice((*range(2, H - 2),) * 4 + (0, 1, H - 2, H - 1)) if made is None else rng.randrange(4, H - 4)
    at = (2 * rng.randrange(W // 2) + (y & 1), y)
    here = tiles[tile(at)]
    here[0] = OCEAN if ship or rng.random() < 0.05 else rng.randrange(OCEAN)
    for t in tiles:
        t[2] = (rng.choice((2, 2, 4)) if made == "sail" else 2) if t[0] == OCEAN else 1 if made else rng.choice((1, 1, 1, 1, 1, 3))
        t[1] = rng.choice((0, 0, 0, 0, 4, 8, 0xC, 0x10, 0x40, 0x42, 0x80, 0x82, 0xC2))
        t[3] = rng.choice((15, 15, 0, *range(8)))
    here[2] = 2 if here[0] == OCEAN else 1
    units, taken = [], set()

    def unit(t, owner, where, **more):
        units.append({"type": t, "owner": owner, "at": where, "spent": 0, "last": rng.choice((-1, *range(8))), "wait": 0,
                      "orders": rng.choice((0xFF, 0xFF, 0xFF, 1, 2)), **more})
        taken.add(where)
        tiles[tile(where)][1] |= 1
        tiles[tile(where)][3] = owner

    moves = KINDS[kind][1] * 3
    unit(kind, 0, at, orders=rng.choice((0xFF, 0xFF, 0xFF, 1, 2, 0xC)), spent=rng.choice((0, 0, 0, moves - 3, rng.randrange(moves))),
         wait=rng.choice((0, 5, 29, 30, 31)))
    riders = [2, 4, 4, 9, 15, 19, 46, 46]
    for _ in range(0 if made in ("leader", "raid") else rng.choice((0, 0, 1, 1, 2, 4)) if not ship else rng.choice((1, 2, 3, 4, 5))):
        unit(rng.choice(riders), 0, at, orders=3 if ship else rng.choice((0xFF, 1, 2)))
    near = [t for t in around(at) if t not in taken]
    cities = []

    def city(where, owner):
        t = tiles[tile(where)]
        if t[0] == OCEAN and rng.random() < 0.97:
            t[0], t[2] = 2, 1
        t[1] = (t[1] & 1) | 2 | rng.choice((0, 0, 4, 0x10, 0x30))
        t[3] = owner
        cities.append({"at": where, "owner": owner, "size": rng.choice((1, 2, 3, 5, 8, 12, 20, 40, 127))})
        taken.add(where)

    if not ship and rng.random() < 0.2:
        city(at, 0)
    rng.shuffle(near)
    if made == "sail":                  # open water around, cities to choose from beyond it
        for t in near:
            tiles[tile(t)][0], tiles[tile(t)][2] = OCEAN, 2
        units[0]["orders"], units[0]["wait"] = 0xFF, 0
        units[1]["type"] = 4
    if made == "leader":                # guards one to four steps away
        for steps in rng.sample((2, 3, 4), 2):
            where = ((at[0] + 2 * steps) % W, at[1]) if rng.random() < 0.5 else (at[0], at[1] + 2 * steps)
            if where[1] < H and where not in taken:
                unit(rng.choice((2, 4, 9, 46)), 0, where)
    if made == "raid":                  # a person's city two to four steps away, nothing beside the unit
        steps = rng.choice((2, 3, 4))
        dx, dy = rng.choice(((2 * steps, 0), (-2 * steps, 0), (steps, steps), (-steps, -steps), (steps, -steps)))
        where = ((at[0] + dx) % W, at[1] + dy)
        if 0 <= where[1] < H:
            city(where, rng.randrange(1, 8))
    if near and not made and (aim or rng.random() < 0.5):
        city(near.pop(), rng.randrange(int(aim), 8))
    if near and not made and rng.random() < 0.2:
        city(near.pop(), rng.randrange(1, 8))
    for _ in range(rng.choice((2, 3, 5)) if made == "sail" else rng.choice((0, 0, 1, 2, 4))):
        y = rng.randrange(H)
        far = (2 * rng.randrange(W // 2) + (y & 1), y)
        if far not in taken:
            city(far, rng.randrange(0, 8))
    for _ in range(0 if made else rng.choice((0, 0, 0, 1, 1, 2, 4)) if not aim else rng.choice((0, 0, 1))):
        if near:
            unit(rng.choice((2, 4, 9, 19, 46, 32, 36)), rng.choice((0, *range(1, 8))), near.pop())
    if rng.random() < 0.1 and cities:
        c = rng.choice(cities)
        if c["at"] != at:
            unit(rng.choice((2, 3)), c["owner"], c["at"])
    # Treasuries around the marks of the amount, and whole ones as in Fall of Rome.
    gold = [rng.choice((0, 30, 49, 50, 60, 99, 100, 101, 124, 400, 999, 1000, 1001, 1099, 1100, 9688, 9919, 30000, -20,
                        rng.randrange(31000))) for _ in range(8)]
    ranks = rng.sample(range(8), 8) if rng.random() < 0.6 else [7] * 8
    return {"tiles": tiles, "units": units, "cities": cities, "mover": 0, "gold": gold, "ranks": ranks,
            "tally": [rng.choice((0, 1, 2, 4, 5, 9, 43)) for _ in range(8)], "people": [rng.choice((0, 5, 40, 300)) for _ in range(8)],
            "humans": 0xFF if (aim or made) and rng.random() < 0.8 else rng.choice((0, 0xFF, 0xFE, rng.randrange(256))), "mode": rng.choice((0,) * 9 + (3,)),
            "year": rng.choice((-4000, 199, 200, 201, 1500, 5159)), "turn": rng.randrange(1, 40), "options": rng.choice((0, 0, 0x8000)),
            "barred": rng.choice(((), (), (5,), (OCEAN,))), "draws": [rng.randrange(1 << 15) for _ in range(64)],
            "finder": rng.choice((-1, *range(8))), "pays": rng.randrange(2), "viewer": rng.choice((1, 1, 2, 7)), "known": rng.choice((0, 0xFF)),
            "reach": rng.choice((0xFF, 0xFF, 0x02, 0))}


def partisans(rng):
    """Partisans on land beside a defended city of another civ, alone or in a pair, which they besiege."""
    while True:
        case = random_case(rng)
        mover, at = case["units"][0], case["units"][0]["at"]
        beside = [c for c in case["cities"] if c["owner"] and c["at"] in around(at)]
        guarded = [c for c in beside if c["at"] in {u["at"] for u in case["units"]}]
        if KINDS[mover["type"]][0] != 0 or case["tiles"][tile(at)][0] == OCEAN or not beside:
            continue
        mover["type"] = 9
        if not guarded:
            c = beside[0]
            case["units"].append({"type": 3, "owner": c["owner"], "at": c["at"], "spent": 0, "last": -1, "wait": 0, "orders": 2})
            case["tiles"][tile(c["at"])][1] |= 1
        return case


def encode(case, outcome, o):
    answer, unit, gold, awake = outcome
    j = lambda rows: "+".join(",".join(map(str, r)) for r in rows) or "-"
    c = case
    return " ".join([
        ",".join(f"{t[0]:x}{t[1]:02x}{t[2]:x}{t[3]:x}" for t in c["tiles"]),
        j((u["type"], u["owner"], *u["at"], u["spent"], u["last"], u["wait"], u["orders"]) for u in c["units"]),
        j((*k["at"], k["owner"], k["size"]) for k in c["cities"]),
        ",".join(map(str, c["gold"])), ",".join(map(str, c["ranks"])), ",".join(map(str, c["tally"])), ",".join(map(str, c["people"])),
        ",".join(map(str, (c["humans"], c["mode"], c["year"], c["turn"], c["options"], c["finder"], c["pays"], c["reach"]))),
        ",".join(map(str, c["barred"])) or "-", ",".join(map(str, o.draws)) or "-", "->",
        str(answer), ",".join(map(str, unit)), "+".join(o.log) or "-", ",".join(map(str, gold)), ",".join(map(str, awake)) or "-"])


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=3000)
    p.add_argument("--seed", type=int, default=876)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    p.add_argument("--pairs", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, tally = Original(binary), random.Random(a.seed), [], collections.Counter()
    for k in range(a.count + a.count // 10):
        case = random_case(rng) if k < a.count else partisans(rng)
        outcome = o.visit(case)
        lines.append(encode(case, outcome, o))
        who = "ship" if KINDS[case["units"][0]["type"]][0] == 2 else "land"
        names = [e.split(":")[0] for e in o.log]
        did = next((n for n in ("disband", "remove", "land", "pillage") if n in names), None)
        if "ransom" in names:
            did = "ransom paid" if case["pays"] else "ransom refused"
        tally[f"{who}: {did or 'orders ' + hex(outcome[1][0])}"] += 1
    print(json.dumps({"tally": dict(sorted(tally.items())), "instructions": len(o.seen)}, indent=1))
    header = ("# tiles(terrain bits landmass owner) units(type,owner,x,y,spent,last,wait,orders; the first is asked) cities(x,y,owner,size) gold[8] "
              "ranks[8] cities[8] population[8] humans,mode,year,turn,options,way,pays,reach barred-terrains draws -> answer "
              "orders,spent,last,mission,wait,x,y calls gold[8] woken-passengers\n")
    both, effects = [], collections.Counter()
    while len(both) < 2000:
        case = {**random_case(rng), "pays": 0}
        # A unit inside another civ's city cannot happen: the tile's owner and the city's would differ.
        homes = {c["at"]: c["owner"] for c in case["cities"]}
        if any(homes.get(u["at"], u["owner"]) != u["owner"] for u in case["units"]):
            continue
        refused = o.visit(case)
        if "ransom" not in o.log:
            continue
        both.append(encode(case, refused, o))
        amount = next(int(e.split(":")[1]) for e in o.log if e.startswith("amount"))
        assert refused[2] == case["gold"] and refused[1][0] == 0x1C and refused[0] == 0 and not any(e.startswith("stack") for e in o.log)
        target = next(c for c in case["cities"] if list(c["at"]) == refused[1][5:])
        case["pays"] = 1
        paid = o.visit(case)
        both.append(encode(case, paid, o))
        gold = list(case["gold"])
        gold[target["owner"]] -= amount
        assert paid[2] == gold and paid[0] == 1, (paid, gold)
        effects["stacks removed: " + str(sum(e.startswith("stack") for e in o.log))] += 1
    pairs = header + "\n".join(both) + "\n"
    if a.pairs:
        a.pairs.write_text(pairs)
    text = header + "\n".join(lines) + "\n"
    asked = tally["land: ransom paid"] + tally["land: ransom refused"]
    assert asked > 200 and tally["ship: land"] > 0, tally
    report = {"probe": "tools/barbarian_unit_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe", "routine": hex(ROUTINE),
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed,
              "ransoms_asked": asked, "tally": dict(sorted(tally.items())), "instructions_reached": len(o.seen),
              "pairs": {"positions": len(both) // 2, "refused": "gold untouched, no stack removed, orders 0x1c into the city",
                        "paid": "the owner's gold less the amount, every barbarian stack of the 20 tiles handed to 0x56ad46, the unit's turn over",
                        "stacks_removed_when_paid": dict(sorted(effects.items())), "sha256": hashlib.sha256(pairs.encode()).hexdigest()},
              "static": ["the unit loop 0x51b414 and its dispatcher 0x51b2bf: two passes over the slots from the highest, up to 20 visits a unit",
                         "0x4745a5: civ 0 comes first in the round, except in one that a loaded game resumes",
                         "0x50ae64: the tribe in the box is line (5x + 3y) mod count of @BARBARIANS in City.txt, by the city's place"],
              "noted": ["the 25 gold a citizen count the city nearest to the unit, not always the one threatened",
                        "a journey's sign in y is taken from -3, not from the unit's row: always downwards"],
              "not_tested": ["aircraft 0x50b725 and submarines 0x50c6d0", "several maps", "network games", "a running game"],
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")


if __name__ == "__main__":
    main()
