#!/usr/bin/env python3
"""The original's spaceship (#97), routine by routine, from the unpatched civ2.bak under Unicorn on synthetic numbers.

* figures: 0x5519b3(civ, all): what the parts carry (0x5515d0, 0x5516d6), mass, flight, percentages, the chance of
  success, and the colonists and years it writes; with the real calendar 0x46da89 and the advance test 0x49c820.
* race: 0x55376f, whether the race is on, and 0x5537c9(civ), whether a computer has a person to fear in it.
* part: 0x552c3e(civ, group) for a computer: which part it adds, and whether it launches (0x551eb9 is replaced and
  recorded here).
* launch: 0x551eb9(civ): the flags, the turn of the first launch, and the words between the civilizations. Its messages
  and the production chooser 0x434d81 of its cities are replaced and recorded, and so is 0x4545d2(launcher, other,
  0x10000).
* capital: 0x487d82(civ), when the capital has fallen.
* arrived: 0x487d2b(civ).

The vectors hold synthetic numbers only.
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
import victory_check as base  # noqa: E402

CIV = 3348
FLAGS, ARRIVAL, FOUNDED, PEOPLE, PARTS = 0x5F739E, 0x5F73A0, 0x5F73A2, 0x5F73A4, 0x5F73A6
MASS, SOLAR, CHANCE, LIFE, THRUST, FLIGHT, SOONEST = (0x65B650, 0x65B654, 0x65B658, 0x65B65C, 0x65B648, 0x65B660,
                                                     0x65B64C)
PARADIGM, HUMANS, FIRST_LAUNCH, GAME_OVER = 0x5F5ECC, 0x60765B, 0x60764C, 0x607640
APOLLO, KNOWERS, TREATIES, GOLD, SCORES = 0x607768, 0x60771E, 0x5F68C8, 0x5F68AA, 0x607772
TECHS, FUSION, SPACE_FLIGHT = 0x5F6900, 0x20, 76
WEIGHTS = 0x5F67A4  # @IMPROVE rows 36.., cost byte
LIMITS = (39, 8, 8, 4, 4, 4)
# UI, network and sound: address -> eax.
QUIET = {0x47A074: 0, 0x40CEF0: 0, 0x41B080: 0, 0x4F0910: 0, 0x4AC767: 0, 0x40CFC0: 0, 0x41F4B8: 0}


class Original(base.Original):
    def __init__(self, binary):
        stubs, base.STUBS = base.STUBS, dict(QUIET)
        super().__init__(binary)
        base.STUBS = stubs
        self.calls, self.told = [], []
        from unicorn import UC_HOOK_CODE

        def say(cpu, _address, _size, _):
            key = struct.unpack("<I", cpu.mem_read(cpu.reg_read(self.sp) + 4, 4))[0]
            self.told.append(bytes(cpu.mem_read(key, 24)).split(b"\0")[0].decode("latin1"))
            self._return(cpu, 0)
        self.cpu.hook_add(UC_HOOK_CODE, say, begin=0x41B190, end=0x41B190)

    def recorded(self, address, count, value=0):
        from unicorn import UC_HOOK_CODE

        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack(f"<{count}i", cpu.mem_read(esp + 4, 4 * count))
            self.calls.append((address, *args))
            self._return(cpu, value)
        return self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)

    def ship(self, civ, ship):
        flags, arrival, founded, people, parts = ship
        self.w(FLAGS + CIV * civ, flags, "<B")
        for address, value in ((ARRIVAL, arrival), (FOUNDED, founded), (PEOPLE, people)):
            self.w(address + CIV * civ, value, "<h")
        for k, n in enumerate(parts):
            self.w(PARTS + CIV * civ + 2 * k, n, "<h")

    def read(self, civ):
        values = [self.r(a + CIV * civ, "<h") for a in (ARRIVAL, FOUNDED, PEOPLE)]
        parts = [self.r(PARTS + CIV * civ + 2 * k, "<h") for k in range(6)]
        return ",".join(map(str, [self.r(FLAGS + CIV * civ, "<B"), *values, *parts]))

    def learn(self, civ, advance):
        # 0x49c820 reads the civ's own bits; 0x55376f the masks by advance.
        at = TECHS + CIV * civ + advance // 8
        self.w(at, self.r(at, "<B") | 1 << advance % 8, "<B")
        self.w(0x6076D2 + advance, self.r(0x6076D2 + advance, "<B") | 1 << civ, "<B")


def parts_of(rng):
    kind = rng.randrange(6)
    if kind == 0:
        return (0,) * 6
    if kind == 1:
        return LIMITS
    if kind == 2:
        return (rng.randrange(1, 12), rng.randrange(3), rng.randrange(3), rng.randrange(2), rng.randrange(2),
                rng.randrange(2))
    if kind == 3:
        return (LIMITS[0] - rng.randrange(3), *(rng.randrange(n // 2, n + 1) for n in LIMITS[1:]))
    return tuple(rng.randrange(n + 1) for n in LIMITS)


def text(ship):
    return ",".join(map(str, (*ship[:4], *ship[4])))


def world(o, rng):
    """The numbers that every routine may look at, and their text."""
    o.reset()
    o.calls, o.told = [], []
    turn = rng.choice((1, 40, 150, 199, 200, 260, 330, 400, 499))
    difficulty, humans = rng.randrange(6), rng.choice((0, 2, 2, 2, 6, 0x82))
    flags = rng.choice((0, 0, 0, 4, 8))
    first = rng.choice((-1, -1, -1, turn, max(turn - 7, 0)))
    paradigm = rng.choice((75, 75, 75, 100, 101, 130, 199, 200, 255, 10))
    o.w(base.TURN, turn, "<h")
    o.w(base.DIFFICULTY, difficulty, "<B")
    o.w(HUMANS, humans, "<B")
    o.w(base.FLAGS, flags, "<H")
    o.w(FIRST_LAUNCH, first, "<h")
    o.w(PARADIGM, paradigm, "<B")
    year = o.call(0x46DA89, turn)
    o.w(base.YEAR, year, "<h")
    return [turn, difficulty, humans, flags, first, paradigm], year


def figures_case(o, rng):
    head, _ = world(o, rng)
    civ, everything, fusion = rng.randrange(1, 8), rng.randrange(2), rng.randrange(2)
    ship = (rng.choice((0, 1, 1, 1, 3, 9, 11)), rng.choice((0, 1990)), 0, rng.randrange(5), parts_of(rng))
    o.ship(civ, ship)
    if fusion:
        o.learn(civ, FUSION)
    o.call(0x5519B3, civ, everything)
    numbers = [o.r(a, "<i") for a in (MASS, SOLAR, CHANCE, LIFE, THRUST, FLIGHT, SOONEST)]
    carried = [o.call(0x5515D0, civ, k) for k in range(6)]
    launched = ship[0] & 2
    if launched:
        numbers[-1] = 0  # not written then
    return " ".join(map(str, ["figures", *head, civ, everything, fusion, text(ship), "->",
                              ",".join(map(str, numbers)), ",".join(map(str, carried)), o.read(civ)]))


def many(o, rng):
    ships = {}
    for civ in range(1, 8):
        if rng.random() < 0.45:
            flags = rng.choice((1, 1, 1, 3, 3, 9))
            arrival = rng.choice((1960, 1985, 2003, 2010, 2030)) if flags & 2 or rng.random() < 0.5 else 0
            ships[civ] = (flags, arrival, 0, rng.randrange(4), parts_of(rng))
            o.ship(civ, ships[civ])
    return ships


def listed(ships):
    return "+".join(f"{civ}:{text(ship)}" for civ, ship in ships.items()) or "-"


def race_case(o, rng):
    head, _ = world(o, rng)
    options, over, apollo = rng.choice((0, 0, 0, 0x80)), rng.choice((0, 0, 0, 2)), rng.choice((-1, -1, -2, 3))
    o.w(base.OPTIONS, options, "<H")
    o.w(base.FLAGS, over, "<H")
    o.w(APOLLO, apollo, "<h")
    civ, ships, knowers = rng.randrange(1, 8), many(o, rng), [c for c in range(1, 8) if rng.random() < 0.3]
    for knower in knowers:
        o.learn(knower, SPACE_FLIGHT)
    costs = rng.choice(((8, 16, 32), (8, 16, 32), (10, 5, 200)))
    for k, cost in enumerate(costs):
        o.w(WEIGHTS + 8 * k, cost, "<B")
    race, fear = o.call(0x55376F), o.call(0x5537C9, civ)
    return " ".join(map(str, ["race", *head, options, over, apollo, civ, ",".join(map(str, costs)),
                              ",".join(map(str, knowers)) or "-", listed(ships), "->", race, fear]))


def part_case(o, rng):
    head, _ = world(o, rng)
    computers = [c for c in range(1, 8) if not head[2] >> c & 1]
    civ, group = rng.choice(computers), rng.randrange(3)
    ships = many(o, rng)
    if rng.random() < 0.7:
        full = (LIMITS[0], *(rng.randrange(n + 1) for n in LIMITS[1:3]), *(rng.randrange(1, 5) for _ in range(3)))
        ships[civ] = (1, 0, 0, 0, rng.choice((full, parts_of(rng))))
        o.ship(civ, ships[civ])
    scores = [rng.randrange(8) for _ in range(8)]
    gold = [rng.choice((0, 999, 1000, 5000)) for _ in range(8)]
    for c in range(8):
        o.w(SCORES + c, scores[c], "<B")
        o.w(GOLD + CIV * c, gold[c], "<i")
    sights = rng.randrange(256)
    for c in range(8):
        for k in range(1, 8):
            o.w(0x5F7380 + CIV * c + 2 * k, sights, "<h")
    hook = o.recorded(0x551EB9, 1)
    added = o.call(0x552C3E, civ, group)
    o.cpu.hook_del(hook)
    launches = [c[1] for c in o.calls]
    cleared = "".join(str(int(any(o.r(0x5F7380 + CIV * c + 2 * k, "<h") != sights for k in range(1, 8))))
                      for c in range(8))
    return " ".join(map(str, ["part", *head, civ, group, ",".join(map(str, scores)), ",".join(map(str, gold)),
                              listed(ships), "->", added, ",".join(map(str, launches)) or "-", cleared if sights else "-",
                              o.read(civ)]))


def launch_case(o, rng):
    head, _ = world(o, rng)
    ships = many(o, rng)
    civ = rng.randrange(1, 8)
    ships[civ] = (1, rng.choice((1960, 1990, 2005)), 0, 1, parts_of(rng))
    o.ship(civ, ships[civ])
    reputation = rng.randrange(3)
    o.w(base.REPUTATION + CIV * civ, reputation, "<B")
    words = [[rng.choice((0, 1, 2, 4, 5, 8, 9, 0x2001, 0x47)) for _ in range(8)] for _ in range(8)]
    for a in range(8):
        for b in range(8):
            o.w(TREATIES + CIV * a + 4 * b, words[a][b], "<I")
    cities = [rng.randrange(8) for _ in range(4)]
    o.w(base.CITY_COUNT, 4, "<h")
    for i, owner in enumerate(cities):
        o.w(base.CITIES + 92 * i + 0x56, 1, "<I")
        o.w(base.CITIES + 92 * i + 0x0A, owner, "<B")
    hooks = [o.recorded(0x434D81, 2), o.recorded(0x4545D2, 3)]
    o.call(0x551EB9, civ)
    for hook in hooks:
        o.cpu.hook_del(hook)
    changed = [f"{a},{b},{o.r(TREATIES + CIV * a + 4 * b, '<I')}" for a in range(8) for b in range(8)
               if o.r(TREATIES + CIV * a + 4 * b, "<I") != words[a][b]]
    told = [",".join(map(str, c[1:])) for c in o.calls if c[0] == 0x4545D2]
    chosen = [str(c[1]) for c in o.calls if c[0] == 0x434D81]
    return " ".join(map(str, ["launch", *head, civ, reputation, ",".join(map(str, cities)),
                              "/".join(",".join(map(str, row)) for row in words), listed(ships), "->",
                              o.r(FIRST_LAUNCH, "<h"), base.joined(changed), base.joined(told), base.joined(chosen),
                              o.read(civ)]))


def capital_case(o, rng):
    world(o, rng)
    civ, ship = rng.randrange(1, 8), (rng.choice((0, 1, 3, 9, 11, 19)), 1990, 1980, 3, parts_of(rng))
    o.ship(civ, ship)
    o.call(0x487D82, civ)
    return " ".join(["capital", str(civ), text(ship), "->", base.joined(o.told), o.read(civ)])


def arrived_case(o, rng):
    world(o, rng)
    civ, year, arrival = rng.randrange(1, 8), rng.randrange(1980, 1990), rng.randrange(1980, 1990)
    ship = (rng.choice((0, 1, 2, 3, 11)), arrival, 0, 0, (0,) * 6)
    o.ship(civ, ship)
    o.w(base.YEAR, year, "<h")
    return f"arrived {ship[0]} {arrival} {year} -> {o.call(0x487D2B, civ)}"


HEADER = """# Vectors of tools/spaceship_check.py (unpatched civ2.bak under Unicorn); synthetic numbers.
# ship: flags,arrival,founded,colonists,structurals,propulsion,fuel,habitation,life support,solar panels (words 4 to 9 of the civ's block)
# world: turn difficulty humans flags first_launch paradigm
# figures world civ everything fusion ship -> mass,solar,chance,life,thrust,flight,soonest carried ship
# race world options flags apollo civ costs knowers ships -> race fear
# part world civ group scores gold ships -> part launches sights_cleared ship
# launch world civ reputation city_owners treaties ships -> first_launch treaties_changed told production_chosen ship
# capital civ ship -> messages ship
# arrived flags arrival year -> answer
"""


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    o, rng = Original(binary), random.Random(9700)
    kinds = {"figures": (figures_case, 1000), "race": (race_case, 500), "part": (part_case, 1000),
             "launch": (launch_case, 400), "capital": (capital_case, 60), "arrived": (arrived_case, 60)}
    lines = [fn(o, rng) for fn, count in kinds.values() for _ in range(count)]
    out = HEADER + "\n".join(lines) + "\n"
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routines": ["0x5519b3", "0x5515d0", "0x55376f", "0x5537c9", "0x552c3e", "0x551eb9", "0x487d82", "0x487d2b"],
              "cases": {k: n for k, (_, n) in kinds.items()}, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(out.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(out)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "vectors_sha256")}))


if __name__ == "__main__":
    main()
