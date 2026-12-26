#!/usr/bin/env python3
"""Where the event action CREATEUNIT puts its units (#873): the original's whole handler 0x4d2102(action), executed from
the unpatched civ2.bak under Unicorn.

Every callee runs unchanged but one: the bounds test 0x4030f0, the terrain test 0x57073a (the per-map table 0x66f8c6 holds -2
where the rules close a terrain; the type's ToT flag 0x10 opens it), the ocean test 0x57012c, the city searches 0x42fe9b and
0x57042e, the owner of the units on a tile 0x57054f, the building test 0x43002e, the CRT generator 0x5b11d0 and the name
comparison 0x5b53c0. Replaced: the unit's creation 0x56a1c0, whose arguments are the answer; it also puts the unit on its
tile, as the original does. One map of 8 by 4 tiles, the smallest the engine's fixture has.
The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/create_unit_check.py --report docs/evidence/create-unit.json \\
      --vectors docs/evidence/create-unit-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import map_transit_check as mt

HANDLER, CREATE, SEED = 0x4D2102, 0x56A1C0, 0x5E2590
ACTION, HOME = 0x118000, 0x118200
CITIES, CITY_COUNT, CIVS_MASK = 0x5FD150, 0x607668, 0x60765A
W, H, OCEAN = 8, 4, 10
NAMES = ("Alpha", "Beta", "Gamma", "Delta")
KIND = 5                        # the unit type of every case
LAND, AIR, SEA = 0, 1, 2


class Original(mt.Machine):
    def __init__(self, binary):
        super().__init__(binary)
        self.cpu.mem_map(0x110000, 0x10000)
        self.made = []
        self.hook(CREATE, lambda *_: self.create())
        self.cpu.ctl_flush_tb()

    def create(self):
        kind, owner, x, y, where = self.args(5)
        assert (kind, where) == (KIND, 0)
        self.made.append((owner, x, y))
        record = mt.MAPS + (W // 2 * y + x // 2) * 6
        flags, claim = self.r(record + 1, "<B"), self.r(record + 5, "<B")
        self.w(record + 1, flags | 1, "<B")
        self.w(record + 5, owner << 4 | claim & 15, "<B")
        self.w(mt.UNITS + 40 * (len(self.made) - 1) + 0x12, 0x77, "<B")
        self.back(len(self.made) - 1)

    def run(self, case):
        self.reset()
        self.made = []
        self.w(mt.HEADER, W, "<h")
        self.w(mt.HEADER + 2, H, "<h")
        self.w(mt.CURRENT, 0)
        self.w(mt.ACTIVE, mt.MAPS, "<I")
        self.w(CIVS_MASK, case["alive"], "<B")
        tiles = [[t, 0, 0, 0, 0, 0xF0] for t in case["terrain"]]
        for x, y, owner, *_ in case["cities"]:
            t = tiles[W // 2 * y + x // 2]
            t[1], t[5] = t[1] | 2, owner << 4
        for x, y, owner in case["units"]:
            t = tiles[W // 2 * y + x // 2]
            t[1], t[5] = t[1] | 1, owner << 4
        self.cpu.mem_write(mt.MAPS, bytes(b for t in tiles for b in t))
        for t in range(16):
            self.w(mt.IMPASSABLE + 24 * t, -2 if case["closed"] >> t & 1 else (t * 5) % 7 - 1, "<b")
        self.w(mt.TYPES + 40 * KIND + 9, case["domain"], "<b")
        self.w(mt.TYPES + 40 * KIND + 0x24, case["flags"], "<B")
        self.w(CITY_COUNT, len(case["cities"]), "<h")
        for i, (x, y, owner, coastal, palace) in enumerate(case["cities"]):
            raw = bytearray(92)
            struct.pack_into("<hhh", raw, 0, x, y, 0)
            raw[6], raw[10], raw[11] = 0x80 * coastal, owner, 3
            raw[34:34 + len(NAMES[i])] = NAMES[i].encode()
            raw[54] = 2 * palace
            struct.pack_into("<I", raw, 86, 500 + i)
            self.cpu.mem_write(CITIES + 92 * i, bytes(raw))
        a = bytearray(0x140)
        struct.pack_into("<I", a, 8, case["randomize"] | case["capital"] << 2)
        if case["home"] >= 0:
            self.cpu.mem_write(HOME, NAMES[case["home"]].encode() + b"\0")
            struct.pack_into("<I", a, 0x78, HOME)
        for i, (x, y) in enumerate(case["places"]):
            struct.pack_into("<hhh", a, 0xB8 + 6 * i, x, y, 0)
        struct.pack_into("<bbbbb", a, 0xFC, case["owner"], KIND, len(case["places"]), 0, case["count"])
        self.cpu.mem_write(ACTION, bytes(a))
        self.w(SEED, case["seed"], "<I")
        self.cpu.mem_write(mt.UNITS, bytes(40 * 16))
        answer = self.call(HANDLER, ACTION)
        # The handler answers 0 when a unit finds no location, whatever it has made before that.
        assert answer == (len(self.made) if len(self.made) == case["count"] else 0), (answer, self.made)
        homes = [self.r(mt.UNITS + 40 * i + 0x12, "<B") for i in range(len(self.made))]
        return self.made, homes, self.r(SEED, "<I")


def random_case(rng):
    owner = rng.choice((1, 1, 2, 3))
    closed = rng.choice((0, 0, sum(1 << t for t in range(11) if rng.random() < 0.4), sum(1 << t for t in range(11) if rng.random() < 0.4), 0x7FF))
    terrain = [rng.choice((OCEAN, OCEAN, rng.randrange(10), rng.randrange(10), rng.randrange(10))) for _ in range(W // 2 * H)]
    free = [(2 * i + y % 2, y) for y in range(H) for i in range(W // 2)]
    rng.shuffle(free)
    who = lambda: rng.choice((owner, owner, 1, 2, 3))
    cities = [(*free.pop(), who(), int(rng.random() < 0.5), int(rng.random() < 0.4)) for _ in range(rng.randrange(5))]
    units = [(*free.pop(), who()) for _ in range(rng.randrange(7))]
    units += [(x, y, o) for x, y, o, *_ in cities if rng.random() < 0.4]
    spots = [(x, y) for x, y, *_ in cities + units] + free
    places = [rng.choice(spots) for _ in range(rng.choice((1, 2, 2, 3, 4, 10)))]
    if rng.random() < 0.15:
        places[0] = rng.choice(((W, 1), (0, H), (-1, 0), (2, -1), (300, 300)))
    return {"terrain": terrain, "closed": closed, "domain": rng.choice((LAND, LAND, LAND, AIR, SEA, SEA)),
            "flags": rng.choice((0, 0, 0, 0, 0x10, 0xEF)), "owner": owner, "alive": 0xFF, "cities": cities, "units": units,
            "places": places, "count": rng.choice((1, 1, 1, 2, 3)), "randomize": int(rng.random() < 0.3),
            "capital": int(rng.random() < 0.15), "home": rng.choice((-1, -1, 0, 1, 3)), "seed": rng.randrange(1 << 32)}


def plain(places, terrain, closed, **more):
    return {"terrain": terrain, "closed": closed, "domain": LAND, "flags": 0, "owner": 1, "alive": 0xFF, "cities": [], "units": [],
            "places": places, "count": 1, "randomize": 0, "capital": 0, "home": -1, "seed": 1, **more}


def named():
    """The cases the issue asks for, and those that tell the rules apart. Terrain 5 is closed, 2 is open."""
    ground = [5, 2, OCEAN, 2] * H
    closed = 1 << 5
    return {
        "first closed, second open": plain([(0, 0), (2, 0)], ground, closed),
        "the same, terrain open by the rules": plain([(0, 0), (2, 0)], ground, 0),
        "all closed": plain([(0, 0), (0, 2)], ground, closed),
        "all invalid: closed, ocean, off the map": plain([(0, 0), (4, 0), (W, 0)], ground, closed),
        "closed, but the type may go anywhere": plain([(0, 0), (2, 0)], ground, closed, flags=0x10),
        "an aircraft on closed ground": plain([(0, 0), (2, 0)], ground, closed, domain=AIR),
        "a ship on closed ocean": plain([(4, 0)], ground, 1 << OCEAN, domain=SEA),
        "own city on closed ground": plain([(0, 0), (2, 0)], ground, closed, cities=[(0, 0, 1, 0, 0)]),
        "a ship on ocean with foreign units": plain([(4, 0)], ground, 0, domain=SEA, units=[(4, 0, 2)]),
        "all closed, in the capital": plain([(0, 0)], ground, closed, capital=1, cities=[(2, 1, 1, 0, 1)]),
    }


def rule(case):
    """The static reading of 0x4d2229..0x4d245a and 0x4d2464..0x4d25a1, held against every run."""
    seed, made, on = case["seed"], [], {}
    for x, y, owner in case["units"]:
        on[x, y] = owner
    at = {(c[0], c[1]): c for c in case["cities"]}

    def valid(x, y):
        if not (0 <= x < W and 0 <= y < H):
            return False
        terrain, city = case["terrain"][W // 2 * y + x // 2], at.get((x, y))
        if not case["flags"] & 0x10 and case["closed"] >> terrain & 1:
            return False
        if case["domain"] == SEA:
            return terrain == OCEAN or bool(city and city[3] and city[2] == case["owner"])
        if terrain == OCEAN and case["domain"] != AIR or city and city[2] != case["owner"]:
            return False
        return on.get((x, y), case["owner"]) == case["owner"]

    for _ in range(case["count"]):
        start = 0
        if case["randomize"] and len(case["places"]) > 1:
            seed = (seed * 214013 + 2531011) & 0xFFFFFFFF
            start = (seed >> 16 & 0x7FFF) % len(case["places"])
        place = next((p for p in case["places"][start:] if valid(*p)), None)
        palace = next((c for c in case["cities"] if c[2] == case["owner"] and c[4]), None) if case["capital"] else None
        if palace and (case["domain"] != SEA or palace[3]):
            place = palace[:2]
        if place is None:
            break
        made.append((case["owner"], *place))
        on[place] = case["owner"]
    return made, seed


def encode(case, made, homes, seed):
    lists = lambda rows: "+".join(",".join(map(str, r)) for r in rows) or "-"
    return " ".join(["".join("%x" % t for t in case["terrain"]), str(case["closed"]), f"{case['domain']},{case['flags']},{case['owner']}",
                     lists(case["cities"]), lists(case["units"]), lists(case["places"]),
                     f"{case['count']},{case['randomize']},{case['capital']},{case['home']},{case['seed']}", "->",
                     lists((x, y) for _, x, y in made), ",".join(map(str, homes)) or "-", str(seed)])


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=3000)
    p.add_argument("--seed", type=int, default=873)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, tally, answers = Original(binary), random.Random(a.seed), [], {}, {}
    cases = [(name, case) for name, case in named().items()] + [(None, random_case(rng)) for _ in range(a.count)]
    for name, case in cases:
        made, homes, seed = o.run(case)
        assert (made, seed) == rule(case), (name, case, made, rule(case))
        if name:
            answers[name] = [list(m[1:]) for m in made] or "no unit"
        first = case["places"][0]
        inside = 0 <= first[0] < W and 0 <= first[1] < H
        shut = inside and not case["flags"] & 0x10 and case["closed"] >> case["terrain"][W // 2 * first[1] + first[0] // 2] & 1
        for key, holds in (("made nothing", not made), ("fewer units than asked", 0 < len(made) < case["count"]),
                           ("first location closed", shut), ("first location closed, unit elsewhere", shut and made and not case["capital"]),
                           ("ships", case["domain"] == SEA), ("aircraft", case["domain"] == AIR),
                           ("no location, but in the capital", case["capital"] and made and not rule({**case, "capital": 0})[0])):
            tally[key] = tally.get(key, 0) + bool(holds)
        lines.append(encode(case, made, homes, seed))
    body = ("# terrain of the 8x4 map, closed terrains (bits), domain,ToT flags,owner; cities x,y,owner,coastal,palace; units x,y,owner; "
            "locations; count,randomize,incapital,home city,seed -> units' places, their home cities, seed after\n" + "\n".join(lines) + "\n")
    report = {"probe": "tools/create_unit_check.py", "source": "civ2.bak, Test of Time 1.1, unpatched",
              "source_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "declaration": " ".join(__doc__.split("  CIVTOT_HOME")[0].split()), "contexts": len(lines), "seed": a.seed,
              "named_cases": answers, "tally": tally,
              "static": ["0x4d3c85 calls the handler from the action dispatcher"],
              "not_tested": ["locations on other maps", "a full unit table (the creation is replaced)", "a running game"],
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(body)
    if a.report:
        a.report.write_text(json.dumps(report, indent=1) + "\n")
    print(json.dumps({"named": answers, "tally": tally}, indent=1))


if __name__ == "__main__":
    main()
