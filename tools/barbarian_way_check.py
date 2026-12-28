#!/usr/bin/env python3
"""A barbarian unit on its way to another map, executed from the unpatched civ2.bak under Unicorn: the block
0x50a322..0x50a3c3 of the barbarians' unit AI 0x509a51, from a hand-made frame.

Every callee runs unchanged (0x57393c, 0x57042e, 0x573e89, 0x574505 and their readers) but the crossing 0x571fa0, recorded,
rand 0x5b11d0, whose answers are an input and whose calls are counted, and the menu nobody sees. The world is that of
tools/ai_map_way_check.py with an owner of 0. Not reached: an ordinary game below the highest difficulty, where the draw
reads a local that nothing wrote. The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/barbarian_way_check.py [--check]
"""
import argparse
import hashlib
import json
import os
import random
import sys
from collections import Counter
from pathlib import Path

import ai_map_way_check as way
import map_transit_check as mt

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
REPORT, VECTORS = EVIDENCE / "barbarian-way.json", EVIDENCE / "barbarian-way-vectors.txt"
BLOCK, ON, CROSSED = 0x50A322, 0x50A3C3, 0x50B6E9


class Original(way.Original):
    def __init__(self, binary):
        super().__init__(binary)
        for address, name in ((ON, "on"), (CROSSED, "crossed")):
            self.hook(address, lambda *_, name=name: self._end(name))
        self.cpu.ctl_flush_tb()

    def run(self, case):
        self.setup(case)
        for local, value in {0x6C: self.unit, 0x38: case["at"][0], 0x40: case["at"][1]}.items():
            self.w(way.FRAME - local, value)
        self.cpu.reg_write(self.bp, way.FRAME)
        self.cpu.reg_write(self.sp, way.SP)
        self.cpu.emu_start(BLOCK, 0, count=5_000_000)
        assert self.stop, "the block did not come to an end"
        assert all(c[0] == self.unit and c[2] == 2 for c in self.crossed)
        return f"{self.crossed[0][1] if self.crossed else -1}:{self.drawn}"


def random_case(rng):
    case = way.random_case(rng)
    case["owner"] = 0
    if case["family"] == 0:
        case["difficulty"] = 5
    if rng.random() < 0.7:
        # Somewhere to go: a link the type crosses by, over free ground.
        here = case["map"]
        there = rng.choice([m for m in range(4) if m != here])
        case["links"], case["fly"] = [(here, there, 0), *case["links"][:15]], rng.choice((1, 1, 3, 0xFF))
        for m in (here, there):
            case["tiles"][m][1] &= ~0x43
        case["tiles"][there][0] = case["tiles"][here][0]
        case["impassable"], case["barred"] = [0] * 4, rng.choice((0, 0, 0, 1 << there))
    case["draws"] = [rng.choice((0, 0, 2, 250, rng.randrange(32768))) for _ in range(3)]
    return case


def build(binary, count=1000):
    o, rng, lines, seen = Original(binary), random.Random("barbarian way"), [], Counter()
    for _ in range(count):
        case = random_case(rng)
        got = o.run(case)
        seen["crosses"] += not got.startswith("-1")
        seen["draws and stays"] += got == "-1:1"
        lines.append(" ".join(way.encode(case, o.unit, got, "-").split(" ")[:-1]))
    body = way.HEADER_TEXT.split("goes:draws")[0] + "map-crossed-to:draws\n" + "\n".join(lines) + "\n"
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
              "contexts": count, "seen": dict(seen), "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    return json.dumps(report, indent=1) + "\n", body


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed files regenerate")
    a = p.parse_args()
    report, body = build((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes())
    for path, content in ((REPORT, report), (VECTORS, body)):
        if not a.check:
            path.write_text(content)
        elif path.read_text() != content:
            sys.exit(f"{path.name}: does not regenerate")
    print(json.loads(report)["seen"])


if __name__ == "__main__":
    main()
