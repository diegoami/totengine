#!/usr/bin/env python3
"""Which tiles with a city's bit the citizens can work, and what they give (#813).

Executes the unpatched civ2.bak (Test of Time 1.1) under Unicorn, on the harness of tools/palace_waste_check.py: the
city radius 0x4c109f (one byte a tile at 0x6537b0; 0 means a citizen can work it) and, for each of the 21 tiles, the
yield 0x4c22a7(city, tile, kind) for food, shields and trade. No call is replaced and nothing comes from the
installation but the executable; the rules are docs/evidence/palace-waste-rules.txt.

The improvement bytes round the city are drawn so that every combination of 0x02 (city), 0x40 (fortress) and 0x80
(pollution) occurs, with and without road, railroad, irrigation and mine: 0x42 is an airbase, 0x82 a transporter's
byte as well as a polluted city's, 0xc2 a polluted airbase. The tile's owner nibble is the city's civ, another, or none.

  CIVTOT_HOME=... python3 tools/worked_tiles_check.py --report docs/evidence/worked-tiles.json \\
      --vectors docs/evidence/worked-tiles-vectors.txt
"""
import argparse
import collections
import hashlib
import json
import os
import random
import struct
from pathlib import Path

import palace_waste_check as pw
from totctl import parse_rules_text

RADIUS_BYTES = 0x6537B0


def random_case(rng):
    n = pw.STORED * pw.HEIGHT
    y = rng.randrange(1, pw.HEIGHT - 1)
    case = {"terrain": [rng.choice((0, 1, 2, 3, 4, 5, 10)) for _ in range(n)],
            "improvements": [rng.choice((0, 0x02, 0x40, 0x42, 0x80, 0x82, 0xC0, 0xC2)) | rng.choice((0, 0, 0x10, 0x30, 0x04, 0x08, 0x0C))
                             for _ in range(n)],
            "owners": [rng.choice((15, 1, 1, 4)) for _ in range(n)],
            "split": 0, "flat": rng.randrange(2), "humans": rng.randrange(256), "difficulty": 2, "railroad": rng.randrange(256),
            "governments": [rng.randrange(7) for _ in range(8)], "units": []}
    x = 2 * rng.randrange(pw.STORED) + y % 2
    case["cities"] = [{"x": x, "y": y, "map": 0, "alive": 1, "owner": 1, "size": 8, "flags": rng.choice((0, 2)),
                       "built": (rng.random() < 0.3) << 24 | (rng.random() < 0.3) << 25, "production": 3, "worked": 1 << 20}]
    at = pw.tile(x, y)
    case["terrain"][at], case["improvements"][at], case["owners"][at] = 1, 0x12, 1
    return case


def run_case(o, case):
    pw.setup(o, case)
    for i, (terrain, owner) in enumerate(zip(case["terrain"], case["owners"])):
        o.write(pw.TILES + 6 * i + 3, 2 if terrain == 10 else 1, "<B")
        o.write(pw.TILES + 6 * i + 5, owner << 4, "<B")
    o.call(0x4C109F, 0)
    blocked = list(o.cpu.mem_read(RADIUS_BYTES, 20))
    yields = []
    for k in range(21):
        for what in range(3):
            o.call(0x4C22A7, 0, k, what)
            yields.append(struct.unpack("<i", struct.pack("<I", o.cpu.reg_read(o.ax)))[0])
    return blocked, yields


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=400)
    args = parser.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    rules = pw.RULES.read_text()
    o, rng = pw.Original(binary, parse_rules_text(rules)), random.Random(813)
    lines, seen = [], collections.Counter()
    for _ in range(args.cases):
        case = random_case(rng)
        blocked, yields = run_case(o, case)
        c = case["cities"][0]
        tiles = "".join("%x%02x%x" % t for t in zip(case["terrain"], case["improvements"], case["owners"]))
        lines.append(" ".join(map(str, [case["flat"], case["railroad"], ",".join(map(str, case["governments"])), "%d,%d" % (c["x"], c["y"]),
                                        c["flags"], c["built"], tiles, "->", ",".join(map(str, blocked)), ",".join(map(str, yields))])))
        for k, b in enumerate(blocked):
            x, y = c["x"] + pw.RADIUS[k][0], c["y"] + pw.RADIUS[k][1]
            if not 0 <= y < pw.HEIGHT or case["flat"] and not 0 <= x < 2 * pw.STORED:
                seen["beyond the edge: %d" % b] += 1
                continue
            i = pw.tile(x % (2 * pw.STORED), y)
            seen["bits 0x%02x, %s: %d" % (case["improvements"][i] & 0xC2, "no owner" if case["owners"][i] == 15 else "owned", b)] += 1
    text = ("# flat railroad governments x,y flags buildings tiles(terrain digit, improvement byte, owner nibble; 10 x 16 stored) -> "
            "blocked(20 bytes of 0x6537b0) yields(food, shields, trade of tiles 0..20)\n" + "\n".join(lines) + "\n")
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched", "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "source": "native probe", "rules_sha256": hashlib.sha256(rules.encode()).hexdigest(),
        "routines": ["0x4c109f (radius)", "0x57042e (city on a tile)", "0x4c22a7 (yield)"],
        "command": "python3 tools/worked_tiles_check.py --report docs/evidence/worked-tiles.json --vectors docs/evidence/worked-tiles-vectors.txt",
        "replacement_callees": [], "cases": len(lines), "tiles by bits, owner and answer": dict(sorted(seen.items())),
        "not_reached": ["units on the tiles, unseen tiles and other cities' workers (availability_check.py)"],
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "tiles by bits, owner and answer", "vectors_sha256")}, indent=1))


if __name__ == "__main__":
    main()
