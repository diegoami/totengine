#!/usr/bin/env python3
"""A person's Settlers join the city they stand in, executed from the unpatched civ2.bak under Unicorn: 0x547631, which the key B
and the menu's "Build New City" and "Join City" both call.

Random units of every role, on land, at sea, in a city, beside one or alone; cities of three civs, of every size, with and
without an aqueduct and a sewer; the Rules' number "Aqueduct needed to exceed this size" (0x5f5ec1) is random too.

The name that the menu Orders gives to the row, and whether it is grey, come from the routine that prepares the menus
(0x4bf9b6), which runs whole for the same unit in the same place; replaced there is what the menu's window is told: grey
(0x53a719), checked (0x53a698), a whole menu (0x53a907) and a new name with its label (0x4bf95d).

Replaced: the boxes, recorded by key with the number that is put into them (0x4a24f0); the founding of a city (0x432810,
recorded, and answered with "none"); the loss of the unit (0x56a8c2, recorded); the city window's refresh (0x4ee094, recorded
with its city), drawing and sound. The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/join_city_check.py [--check]
"""
import argparse
import hashlib
import json
import os
import random
import struct
import sys
from collections import Counter
from pathlib import Path

import ai_map_way_check as way
import city_transporter_check as ct
import map_transit_check as mt

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
REPORT, VECTORS = EVIDENCE / "join-city.json", EVIDENCE / "join-city-vectors.txt"
COMMAND, MENUS, LIMIT = 0x547631, 0x4BF9B6, 0x5F5EC1
ROW, NAMES = 0x401, {50: "new", 51: "join"}
MOVING = 0x67A6E8
AQUEDUCT, SEWER, SEA, LAND = 9, 23, 10, 2
W, H = way.W, way.H


def random_case(rng):
    place = lambda: (2 * rng.randrange(1, W // 2 - 1), 2 * rng.randrange(2, H // 2 - 2))
    limit = rng.choice((8, 8, 8, rng.randrange(1, 40)))
    size = lambda: max(1, min(127, rng.choice((limit - 1, limit, limit + 1, rng.randrange(1, 60)))))
    spots = list({place() for _ in range(rng.choice((1, 2, 3, 4)))})
    cities = [(*s, rng.choice((1, 1, 2, 3)), size(), rng.randrange(2), rng.randrange(2)) for s in spots]
    x, y = rng.choice(spots)
    where = rng.random()
    if where > 0.9:
        x, y = place()
    elif where > 0.75:
        x, y = x + rng.choice((-1, 1)), y + rng.choice((-1, 1))
    return {"at": (x, y), "role": rng.choice((5, 5, 5, 5, 5, 5, rng.randrange(8))), "sea": int(rng.random() < 0.08), "limit": limit,
            "spent": rng.choice((0, 0, 1, 2, 3)), "home": rng.choice((255, 0)), "cities": cities}


class Original(ct.Original):
    def __init__(self, binary):
        super().__init__(binary)
        self.hook(0x432810, lambda *_: (self.keys.append("FOUND"), self.back(-1)))
        self.hook(0x4A24F0, lambda *_: (self.keys.append("=%d" % (self.args(2)[1] & 0xFF)), self.back(0)))
        self.hook(0x4EE094, lambda *_: (self.keys.append("city%d" % self.args(1)[0]), self.back(0, 4)))
        self.hook(0x435FD0, lambda *_: self.box())
        self.hook(0x41B190, lambda *_: self.box())
        self.hook(0x467C89, lambda *_: self.back(0))
        self.hook(0x53A719, lambda *_: (self.row(*self.args(2)), self.back(0, 8)))
        self.hook(0x4BF95D, lambda *_: (self.row(self.args(3)[0], self.args(3)[2], self.args(3)[1]), self.back(0)))
        for told in (0x53A698, 0x53A907):
            self.hook(told, lambda *_: self.back(0, 8))

    def row(self, item, grey, label=None):
        if item == ROW:
            self.grey = grey != 0
            self.label = label or self.label

    def run(self, case):
        self.reset()
        self.case, self.keys, self.listed, self.drawn = {"rand": 0, "pick": -1}, [], [], 0
        self.w(mt.HEADER, W, "<h")
        self.w(mt.HEADER + 2, H, "<h")
        self.w(mt.CURRENT, 0)
        tiles = bytearray(bytes((LAND, 0, 0, 1, 0, 0xF0)) * (W // 2 * H))
        at = lambda x, y: (W // 2 * y + (x >> 1)) * 6
        for i, (x, y, owner, size, aqueduct, sewer) in enumerate(case["cities"]):
            record = bytearray(92)
            struct.pack_into("<hhh", record, 0, x, y, 0)
            record[0xA], record[0xB] = owner, size
            for building, there in ((AQUEDUCT, aqueduct), (SEWER, sewer)):
                record[0x36 + building // 8] |= there << building % 8
            struct.pack_into("<I", record, 0x56, 901 + i)
            self.cpu.mem_write(ct.CITIES + 92 * i, bytes(record))
            tiles[at(x, y) + 1] |= 2
            tiles[at(x, y) + 5] = owner << 4
        self.w(ct.CITY_COUNT, len(case["cities"]), "<h")
        x, y = case["at"]
        tiles[at(x, y) + 1] |= 1
        if case["sea"]:
            tiles[at(x, y)] = SEA
        self.cpu.mem_write(mt.MAPS, bytes(tiles))
        self.w(mt.ACTIVE, mt.MAPS, "<I")
        self.w(mt.TABLE, mt.MAPS, "<I")
        base = mt.TYPES + 40
        self.w(base + 0xA, 3, "<B")
        self.w(base + 0x12, case["role"], "<b")
        self.w(LIMIT, case["limit"], "<B")
        record = mt.UNITS
        self.cpu.mem_write(record, struct.pack("<hhhH", x, y, 0, 0))
        for offset, value in ((8, 1), (9, 1), (0xA, case["spent"]), (0x11, 255), (0x12, case["home"])):
            self.w(record + offset, value, "<B")
        self.cpu.mem_write(record + 0x1A, struct.pack("<hhi", -1, -1, 100))
        self.w(mt.UNIT_COUNT, 1, "<h")
        self.w(way.HUMANS, 2, "<B")
        self.w(0x67A6E0, 1)
        self.w(ct.ACTIVE, 0, "<h")
        self.w(MOVING, 1)
        self.label, self.grey = None, None
        self.call(MENUS)
        menu = NAMES[self.label] + ("-grey" if self.grey else "")
        self.call(COMMAND)
        sizes = ",".join(str(self.r(ct.CITIES + 92 * i + 0xB, "<B")) for i in range(len(case["cities"])))
        return f"{'+'.join(self.keys) or '-'} {sizes} {menu}"


def build(binary, count=1500):
    o, rng, lines, seen = Original(binary), random.Random("join city"), [], Counter()
    for _ in range(count):
        case = random_case(rng)
        got = o.run(case)
        does = got.split(" ")[0]
        seen["joins" if "LOST" in does else does.split("+")[-1].split("=")[0]] += 1
        seen["menu " + got.split(" ")[2]] += 1
        here = next((c for c in case["cities"] if c[:2] == case["at"]), None)
        seen["joins a foreign city"] += "LOST" in does and here[2] != 1
        seen["joins without a move left"] += "LOST" in does and case["spent"] == 3
        seen["refused with an aqueduct"] += "ONLY10" in does and here[4]
        first = ":".join(map(str, (*case["at"], case["role"], case["sea"], case["limit"], case["spent"])))
        lines.append(f"{first} {','.join(':'.join(map(str, c)) for c in case['cities'])} {got}")
    body = ("# x:y:role:sea:limit:spent cities(x:y:owner:size:aqueduct:sewer) what-is-done sizes the-menu's-row; the unit is civ 1's\n"
            + "\n".join(lines) + "\n")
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
