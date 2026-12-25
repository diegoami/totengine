#!/usr/bin/env python3
"""Shield waste in a city that builds a Palace (#804): the original's city totals on authored worlds.

Executes the unpatched civ2.bak (Test of Time 1.1) under Unicorn for one city of a small synthetic world,
in the order of the recalculation 0x4c5268 with fixed workers: 0x4c109f (radius), 0x4c13fe (the capital
search: distance 0x653808, the other city with a Palace 0x653880, the connection 0x6537f4), 0x4c1bdf (unit
support 0x6537e8), 0x4c2b1f for every worked tile, then 0x4c506e, 0x4c34b6 and 0x4c3919 (the production
multipliers and the waste 0x6537ec). No call is replaced and nothing comes from the installation but the
executable: the rules are docs/evidence/palace-waste-rules.txt, authored for this check.

What the routine says (0x4c3c9e..0x4c3d17): the waste is dropped for civ 0, governments 6 and 4, and in a
city whose production byte is -1 (the Palace) while 0x653880 is negative. 0x4c13fe leaves that word negative
when no other living city of the same owner has a Palace: the city's own Palace, dead slots and other civs'
Palaces do not count, a Palace on another map does (and, by the instructions at 0x4c1592, one 32 or more
away: these maps are too small to run that).

  CIVTOT_HOME=... python3 tools/palace_waste_check.py --report docs/evidence/palace-waste.json \\
      --vectors docs/evidence/palace-waste-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

from connections_check import OriginalConnection
from totctl import parse_rules_text

RULES = Path(__file__).resolve().parents[1] / "docs/evidence/palace-waste-rules.txt"
CITY, UNIT, CIV, TILES = 0x5FD150, 0x607C58, 0x5F68A0, 0x700000
STORED, HEIGHT = 10, 16
PALACE, RAILROAD = 1, 67
WASTE, CAPITAL, DISTANCE, LINK, SUPPORT, SHIELDS = 0x6537EC, 0x653880, 0x653808, 0x6537F4, 0x6537E8, 0x65384C
RADIUS = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2), (2, -2), (2, 2), (-2, 2),
          (-2, -2), (1, -3), (3, -1), (3, 1), (1, 3), (-1, 3), (-3, 1), (-3, -1), (-1, -3), (0, 0))


class Original(OriginalConnection):
    def __init__(self, binary, rules):
        super().__init__(binary)
        self.data = bytes(self.cpu.mem_read(0x5CC000, 0xC0000))
        for i, row in enumerate(rules["UNITS"]["rows"]):
            for off, value in ((4, int(row[13], 2) & 255), (5, int(row[13], 2) >> 8), (9, int(row[2])), (18, int(row[11]))):
                self.put_rule(0x5F4700 + 40 * i + off, value)
        for i, row in enumerate(rules["COSMIC"]["rows"]):
            self.put_rule(0x5F5EB8 + i, int(row[0]))
        for i, row in enumerate(rules["TERRAIN"]["rows"]):
            for off, field in ((4, 1), (5, 2), (6, 3), (7, 4), (8, 5), (12, 7), (13, 11)):
                self.put_rule(0x5D11EC + 24 * i + off, int(row[field]))
        self.cpu.mem_write(0x5F5C18, b"\xff" * 28)      # no wonder expires
        self.data = bytes(self.cpu.mem_read(0x5CC000, 0xC0000))

    def put_rule(self, address, value):
        self.write(address, value & 255, "<B")

    def call(self, address, *args):
        self.cpu.mem_write(0x108000, struct.pack("<" + "I" * (len(args) + 1), 0x100000, *args))
        self.cpu.reg_write(self.sp, 0x108000)
        self.cpu.emu_start(address, 0x100000, count=20_000_000)
        assert self.cpu.reg_read(self.ip) == 0x100000, f"{address:#x} did not return"

    def word(self, address):
        return struct.unpack("<i", self.cpu.mem_read(address, 4))[0]


def tile(x, y):
    return y * STORED + x // 2


def random_case(rng):
    n = STORED * HEIGHT
    case = {"terrain": [rng.choice((0, 1, 1, 2, 3, 3, 4, 4, 5)) for _ in range(n)],
            "improvements": [rng.choice((0, 0x10, 0x10, 0x14, 0x18, 0x30, 0x08, 0x0C)) for _ in range(n)],
            "split": rng.choice((0, 0, 0, 1)), "flat": rng.randrange(2), "humans": rng.randrange(256),
            "difficulty": rng.randrange(6), "railroad": rng.randrange(256),
            "governments": [rng.choice((0, 1, 1, 2, 2, 3, 4, 5, 5, 6)) for _ in range(8)]}
    places = []
    while len(places) < rng.randrange(2, 6):
        y = rng.randrange(3, HEIGHT - 3)
        x = 2 * rng.randrange(STORED) + y % 2
        if all(min(abs(x - a), 2 * STORED - abs(x - a)) + abs(y - b) >= 4 for a, b in places):
            places.append((x, y))
    cities = case["cities"] = []
    main = rng.choice((1, 1, 2, 3, 3, 7, 0))
    for i, (x, y) in enumerate(places):
        built = sum(1 << b for b in (7, 15, 16, 19, 20, 21, 29) if rng.random() < (0.5 if b == 15 else 0.2))
        cities.append({"x": x, "y": y, "map": 0, "alive": 1, "owner": main if i == 0 or rng.random() < 0.6 else 4,
                       "size": rng.randrange(1, 12), "flags": rng.choice((0, 0, 0, 2)),
                       "built": built | (rng.random() < (0.15 if i == 0 else 0.4)) << PALACE,
                       "production": rng.choice((-1, -1, -1, 1, 0, 3, -2, -39)),
                       "worked": 1 << 20 | sum(1 << k for k in range(20) if rng.random() < 0.6
                                                 and (not case["flat"] or 0 <= x + RADIUS[k][0] < 2 * STORED))})
    kin = [c for c in cities[1:] if c["owner"] == main and c["built"] >> PALACE & 1]
    if len(kin) == 1 and rng.random() < 0.4:
        # The one other Palace stands on another map (it counts), or was razed. A razed one is drawn
        # only where the waste does not depend on its distance: the city builds a Palace.
        kin[0]["map"], case["elsewhere"] = 1, 1
    elif len(kin) == 1 and rng.random() < 0.5 and main:
        kin[0]["alive"] = 0
        cities[0]["production"] = -1
        case["governments"][main] = rng.choice((0, 1, 2, 3, 5))
    case["units"] = [{"type": rng.randrange(4), "owner": rng.choice((main, main, main, 4)),
                      "home": rng.choice((0, 0, 0, 1)), "alive": int(rng.random() < 0.9)}
                     for _ in range(rng.randrange(9))]
    for c in cities:
        if c["alive"] and not c["map"]:
            case["improvements"][tile(c["x"], c["y"])] = 0x12
    for u in case["units"]:
        if u["alive"]:                                  # units stand in their home city
            case["improvements"][tile(cities[u["home"]]["x"], cities[u["home"]]["y"])] |= 1
    return case


def setup(o, case):
    o.cpu.mem_write(0x5CC000, o.data)
    owned = {tile(c["x"], c["y"]): c["owner"] for c in case["cities"] if c["alive"] and not c["map"]}
    tiles = bytearray()
    for i in range(STORED * HEIGHT):
        land = 1 + (case["split"] and i % STORED >= STORED // 2)
        tiles += bytes([case["terrain"][i] | 0x40, case["improvements"][i], 0, land, 0xFF, owned.get(i, 15) << 4])
    o.cpu.mem_write(TILES, bytes(tiles))
    for address, value, fmt in (
            (0x6705A0, 2 * STORED, "<h"), (0x6705A2, HEIGHT, "<h"), (0x607638, 0x8000 * case["flat"], "<H"),
            (0x6762F8, 0, "<I"), (0x5DEAA8, TILES, "<I"), (0x62D3EC, -1, "<i"), (0x628BD8, -1, "<i"),
            (0x5D5858, 0, "<I"), (0x5D75A8, 0, "<I"), (0x5D75AC, 0, "<I"), (0x5D75A4, 0, "<I"), (0x5DE648, 0, "<I"),
            (0x607652, 0, "<B"), (0x607658, case["difficulty"], "<B"), (0x60765B, case["humans"], "<B"),
            (0x607666, len(case["units"]), "<h"), (0x607668, len(case["cities"]), "<h"), (0x607648, 50, "<h")):
        o.write(address, value, fmt)
    o.cpu.mem_write(0x6762E8, struct.pack("<4I", *[TILES] * 4))
    o.cpu.mem_write(0x607736, b"\xff" * 56)             # no wonder is built
    for civ in range(8):
        o.write(0x5DEAD0 + 4 * civ, TILES + 0x4000 + 0x400 * civ, "<I")
        o.write(CIV + 3348 * civ + 29, case["governments"][civ], "<B")
        o.write(CIV + 3348 * civ + 96 + RAILROAD // 8, (case["railroad"] >> civ & 1) << RAILROAD % 8, "<B")
    for i, c in enumerate(case["cities"]):
        base = CITY + 92 * i
        o.cpu.mem_write(base, struct.pack("<hhhIBB", c["x"], c["y"], c["map"], c["flags"], c["owner"], c["size"]))
        o.write(base + 50, c["worked"], "<I")
        o.cpu.mem_write(base + 54, c["built"].to_bytes(5, "little"))
        o.write(base + 59, c["production"], "<b")
        o.write(base + 86, (i + 1) * c["alive"], "<I")
    stacks = {}
    for i, u in enumerate(case["units"]):
        if u["alive"]:
            stacks.setdefault(u["home"], []).append(i)
        base, home = UNIT + 40 * i, case["cities"][u["home"]]
        o.cpu.mem_write(base, struct.pack("<hh", home["x"], home["y"]))
        o.cpu.mem_write(base + 8, bytes([u["type"], u["owner"]]))
        o.write(base + 18, u["home"], "<B")
        o.write(base + 26, -1, "<i")
        o.write(base + 30, (i + 1) * u["alive"], "<I")
    for stack in stacks.values():
        for a, b in zip(stack, stack[1:]):
            o.write(UNIT + 40 * a + 28, b, "<h")
            o.write(UNIT + 40 * b + 26, a, "<h")


def run_case(o, case):
    setup(o, case)
    for address in (0x4C109F, 0x4C13FE, 0x4C1BDF):
        o.call(address, 0)
    o.cpu.mem_write(0x653848, bytes(12))
    o.write(0x6537CC, 0, "<i")
    for k in range(21):
        if case["cities"][0]["worked"] >> k & 1:
            o.call(0x4C2B1F, 0, k, 1)
    for address in (0x4C506E, 0x4C34B6, 0x4C3919):
        o.call(address, 0)
    return {name: o.word(at) for name, at in (("capital", CAPITAL), ("distance", DISTANCE), ("link", LINK),
                                              ("support", SUPPORT), ("waste", WASTE), ("shields", SHIELDS))}


def encode(case, out):
    cities = "+".join(",".join(str(c[k]) for k in ("x", "y", "map", "alive", "owner", "size", "flags", "built",
                                                   "production", "worked")) for c in case["cities"])
    units = "+".join(",".join(str(u[k]) for k in ("type", "owner", "home", "alive")) for u in case["units"]) or "-"
    tiles = "".join(f"{t:x}{i:02x}" for t, i in zip(case["terrain"], case["improvements"]))
    return " ".join(map(str, [case["humans"], case["difficulty"], case["flat"], case["split"], case["railroad"],
                              ",".join(map(str, case["governments"])), cities, units, tiles, "->",
                              *(out[k] for k in ("capital", "distance", "link", "support", "waste", "shields"))]))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=1000)
    args = parser.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    rules_text = RULES.read_text()
    o, rng = Original(binary, parse_rules_text(rules_text)), random.Random(804)
    lines, kinds = [], {}
    for _ in range(args.cases):
        case = random_case(rng)
        out = run_case(o, case)
        lines.append(encode(case, out))
        city = case["cities"][0]
        kin = [c for c in case["cities"][1:] if c["owner"] == city["owner"] and c["built"] >> PALACE & 1]
        living = [c for c in kin if c["alive"]]
        assert (out["capital"] < 0) == (not living), lines[-1]
        if city["production"] == -1 and not living:
            assert out["waste"] == 0, lines[-1]
        government = case["governments"][city["owner"]]
        exempt = city["owner"] == 0 or government in (4, 6)
        kind = ("civ 0 or government 4 or 6" if exempt else
                ("builds a Palace" if city["production"] == -1 else "builds something else") + ", " +
                ("no other Palace" if not kin else "the other Palace was razed" if not living else
                 "the other Palace is on another map" if living[0]["map"] else "another city has one") +
                (", has its own" if city["built"] >> PALACE & 1 else ""))
        entry = kinds.setdefault(kind, {"contexts": 0, "with waste": 0})
        entry["contexts"] += 1
        entry["with waste"] += out["waste"] > 0
    text = ("# humans difficulty flat split railroad governments cities(x,y,map,alive,owner,size,flags,buildings,"
            "production,worked) units(type,owner,home,alive) tiles(terrain digit, improvement byte) -> capital "
            "distance link support waste shields(after waste), all of city 0\n" + "\n".join(lines) + "\n")
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "rules_sha256": hashlib.sha256(rules_text.encode()).hexdigest(),
        "routines": ["0x4c109f", "0x4c13fe", "0x4c1bdf", "0x4c2b1f", "0x4c506e", "0x4c34b6", "0x4c3919"],
        "command": "python3 tools/palace_waste_check.py --report docs/evidence/palace-waste.json "
                   "--vectors docs/evidence/palace-waste-vectors.txt",
        "replacement_callees": [],
        "cases": len(lines), "contexts": dict(sorted(kinds.items())),
        "not_reached": ["trade routes, wonders, special resources and rivers", "network games",
                        "a worked tile beyond the edge of a flat map (the original gives it nothing)",
                        "a razed Palace in a city whose waste is charged (its distance is another rule)"],
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "contexts", "vectors_sha256")}, indent=1))


if __name__ == "__main__":
    main()
