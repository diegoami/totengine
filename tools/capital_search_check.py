#!/usr/bin/env python3
"""Which city is the capital, how far it is and how it is connected (#809): the original's search 0x4c13fe.

Executes the unpatched civ2.bak (Test of Time 1.1) under Unicorn for city 0 of authored 60 x 24 worlds, on the harness
of tools/palace_waste_check.py and in its order: 0x4c109f, 0x4c13fe (distance 0x653808, the other city with a Palace
0x653880, the connection 0x6537f4), 0x4c1bdf, 0x4c2b1f for each worked tile, 0x4c506e, 0x4c34b6, 0x4c3919 (waste
0x6537ec), then the corruption 0x4c35a2(0, amount, 0) of an authored amount of trade. No call is replaced and nothing
comes from the installation but the executable; the rules are docs/evidence/palace-waste-rules.txt.

The worlds have what palace_waste_check leaves out: razed Palace cities where the waste is charged, up to three other
Palaces, in a city with its own too, distances past 32, Airports, two landmasses and a second map with landmass
numbers of its own.

  CIVTOT_HOME=... python3 tools/capital_search_check.py --report docs/evidence/capital-search.json \\
      --vectors docs/evidence/capital-search-vectors.txt
"""
import argparse
import collections
import hashlib
import json
import os
import random
from pathlib import Path

import palace_waste_check as pw
from totctl import parse_rules_text

pw.STORED, pw.HEIGHT = 30, 24
AIRPORT = 32
OTHER_MAP = 0x720000
GROUND = (0, 0x10, 0x30)


def random_case(rng):
    n = pw.STORED * pw.HEIGHT
    rail = rng.choice((0.2, 0.9))
    share = rng.choice((0.7, 0.95, 1))
    ground = [(0 if rng.random() > share else 2 if rng.random() < rail else 1) for _ in range(n)]
    case = {"ground": ground, "terrain": [1] * n, "improvements": [GROUND[g] for g in ground],
            "split": int(rng.random() < 0.3), "flat": rng.randrange(2), "humans": rng.randrange(256),
            "difficulty": rng.randrange(6), "railroad": rng.randrange(256),
            "governments": [rng.choice((0, 1, 2, 3, 3, 5)) for _ in range(8)], "units": [],
            "amount": rng.randrange(1, 80), "far_land": rng.choice((1, 2))}
    count, places = rng.randrange(2, 6), []
    while len(places) < count:
        y = rng.randrange(3, pw.HEIGHT - 3)
        x = 2 * rng.randrange(pw.STORED) + y % 2
        if case["flat"] and not places and rng.random() < 0.5:
            x = 4 + y % 2                                   # room for a capital more than 32 away
        if all(min(abs(x - a), 2 * pw.STORED - abs(x - a)) + abs(y - b) >= 4 for a, b in places):
            places.append((x, y))
    main = rng.choice((1, 2, 3))
    case["cities"] = []
    for i, (x, y) in enumerate(places):
        palace = rng.random() < (0.35 if i == 0 else 0.75)
        case["cities"].append({
            "x": x, "y": y, "map": int(i > 0 and rng.random() < 0.15), "alive": int(i == 0 or rng.random() < 0.7),
            "owner": main if i == 0 or rng.random() < 0.8 else 4, "size": rng.randrange(6, 12), "flags": rng.choice((0, 0, 0, 2)),
            "built": palace << pw.PALACE | (rng.random() < 0.3) << AIRPORT, "production": 3,
            "worked": 1 << 20 | sum(1 << k for k in range(20) if rng.random() < 0.8
                                    and (not case["flat"] or 0 <= x + pw.RADIUS[k][0] < 2 * pw.STORED))})
    for c in case["cities"]:
        if c["alive"] and not c["map"]:
            case["improvements"][pw.tile(c["x"], c["y"])] = 0x12
    return case


def run_case(o, case):
    pw.setup(o, case)
    o.cpu.mem_write(OTHER_MAP, bytes([1, 0, 0, case["far_land"], 0xFF, 0xF0]) * (pw.STORED * pw.HEIGHT))
    o.write(0x6762E8 + 4, OTHER_MAP, "<I")
    for address in (0x4C109F, 0x4C13FE, 0x4C1BDF):
        o.call(address, 0)
    o.cpu.mem_write(0x653848, bytes(12))
    o.write(0x6537CC, 0, "<i")
    for k in range(21):
        if case["cities"][0]["worked"] >> k & 1:
            o.call(0x4C2B1F, 0, k, 1)
    for address in (0x4C506E, 0x4C34B6, 0x4C3919):
        o.call(address, 0)
    out = [o.word(at) for at in (pw.CAPITAL, pw.DISTANCE, pw.LINK, pw.WASTE, pw.SHIELDS)]
    o.call(0x4C35A2, 0, case["amount"], 0)
    return out + [o.cpu.reg_read(o.ax)]


def encode(case, out):
    cities = "+".join(",".join(str(c[k]) for k in ("x", "y", "map", "alive", "owner", "size", "flags", "built", "worked"))
                      for c in case["cities"])
    return " ".join(map(str, [case["humans"], case["difficulty"], case["flat"], case["split"], case["railroad"],
                              ",".join(map(str, case["governments"])), cities, "".join(map(str, case["ground"])),
                              case["amount"], "->", *out]))


def kind(case, out):
    city, others = case["cities"][0], case["cities"][1:]
    kin = [c for c in others if c["owner"] == city["owner"] and c["built"] >> pw.PALACE & 1]
    living = [c for c in kin if c["alive"]]
    tags = ["with its own Palace" if city["built"] >> pw.PALACE & 1 else "without a Palace",
            "%d other" % len(living) if len(living) < 2 else "2 or more others"]
    if len(living) < len(kin):
        tags.append("a razed one")
    if out[0] >= 0 and case["cities"][out[0]]["map"]:
        tags.append("found on another map")
    return ", ".join(tags)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=600)
    args = parser.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    rules = pw.RULES.read_text()
    o, rng = pw.Original(binary, parse_rules_text(rules)), random.Random(809)
    lines, kinds, distances = [], collections.Counter(), collections.Counter()
    for _ in range(args.cases):
        case = random_case(rng)
        out = run_case(o, case)
        lines.append(encode(case, out))
        kinds[kind(case, out)] += 1
        distances["0" if out[1] == 0 else "1 to 31" if out[1] < 32 else "32, a Palace farther off" if out[0] >= 0 else "32, none"] += 1
    text = ("# humans difficulty flat split railroad governments cities(x,y,map,alive,owner,size,flags,buildings,worked) "
            "ground(30 x 24 plains: 0 bare, 1 road, 2 railroad; cities stand on road) amount -> capital distance link waste "
            "shields(after waste) corruption(of the amount), all of city 0\n" + "\n".join(lines) + "\n")
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched", "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "source": "native probe", "rules_sha256": hashlib.sha256(rules.encode()).hexdigest(),
        "routines": ["0x4c109f", "0x4c13fe", "0x4c1bdf", "0x4c2b1f", "0x4c506e", "0x4c34b6", "0x4c3919", "0x4c35a2"],
        "command": "python3 tools/capital_search_check.py --report docs/evidence/capital-search.json "
                   "--vectors docs/evidence/capital-search-vectors.txt",
        "replacement_callees": [], "cases": len(lines), "contexts": dict(sorted(kinds.items())),
        "distances": dict(sorted(distances.items())),
        "not_reached": ["a city 0 on another map", "a razed city on another map", "wonders, trade routes, units"],
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "contexts", "distances", "vectors_sha256")}, indent=1))


if __name__ == "__main__":
    main()
