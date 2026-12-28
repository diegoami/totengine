#!/usr/bin/env python3
"""A unit leaves a city by its Transporter, executed from the unpatched civ2.bak under Unicorn: the person's command
0x549ce7 where the active unit stands in a city, with the executor 0x4a8bdf.

Random units, cities of three civs on four maps, some with a Transporter (improvement 35) or the mark of this turn
(0x20000000 of the word +6), wars, and units of the role that interrupts (3) near them.

Replaced: the boxes, recorded by key, the list's entries too; its answer is the case's pick, and the question of the
interrupters is answered "Proceed"; rand, whose calls are counted; drawing, sound, the choice of the map in sight
(0x56e2c3) and the loss of the unit (0x56a8c2, recorded). The original's menu offers the command in a city only where the
city has a Transporter (0x4c0224, static); the routine itself does not ask. The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/city_transporter_check.py [--check]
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
import map_transit_check as mt

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
REPORT, VECTORS = EVIDENCE / "city-transporter.json", EVIDENCE / "city-transporter-vectors.txt"
COMMAND, ACTIVE = 0x549CE7, 0x60764E
CITIES, CITY_COUNT, TRANSPORTER, USED = 0x5FD150, 0x607668, 35, 0x20000000
TREATIES, STRIDE, WAR = 0x5F68C8, 3348, 0x2000
BOXES = (0x411C20, 0x4A9A60, 0x436000)
QUIET = {0x40CF20: 8, 0x40CEF0: 0, 0x56E2C3: 0, 0x40E09A: 0, 0x40D5E0: 8, 0x4EDE27: 0x10, 0x47A074: 0}
W, H = way.W, way.H


def random_case(rng):
    def place(near=None):
        if near and rng.random() < 0.7:
            return (near[0] + rng.choice((-2, 0, 2, 4))) % W, max(0, min(H - 2, near[1] + rng.choice((-2, 0, 2))))
        return rng.randrange(W // 2) * 2, rng.randrange(H // 2) * 2
    here = rng.randrange(4)
    cities, taken = [], set()
    for i in range(rng.choice((1, 2, 3, 5, 7))):
        spot = (*place(), here if i == 0 else rng.randrange(4))
        if spot in taken:
            continue
        taken.add(spot)
        cities.append((*spot, 1 if i == 0 or rng.random() < 0.7 else rng.choice((2, 3)), int(rng.random() < 0.7),
                       int(rng.random() < (0.15 if i == 0 else 0.2)), int(i == 0 or rng.random() < 0.9)))
    others = []
    for _ in range(rng.choice((0, 1, 2, 4))):
        by = rng.choice(cities)
        others.append((*place(by[:2]), rng.choice((by[2], rng.randrange(4))), rng.choice((1, 2, 2, 3)), rng.choice((3, 3, 3, 1)),
                       int(rng.random() < 0.3)))
    return {"map": here, "domain": rng.choice((0, 0, 1, 2)), "spent": rng.choice((0, 0, 1, 2)), "orders": rng.choice((255, 255, 1, 3)),
            "cities": cities, "others": others, "war": rng.randrange(4), "pick": rng.choice((-1, 0, 0, 1, 2)), "rand": rng.randrange(12)}


class Original(mt.Machine):
    def __init__(self, binary):
        super().__init__(binary)
        self.cpu.mem_map(0, 0x1000)
        self.keys, self.listed, self.drawn, self.case = [], [], 0, None
        self.hook(0x5B11D0, lambda *_: self.draw())
        self.hook(0x557B4B, lambda *_: self.back(0, 4))
        self.hook(0x55822A, lambda *_: self.back(0))
        self.hook(0x40CF90, lambda *_: self.box())
        self.hook(0x56A8C2, lambda *_: (self.keys.append("LOST"), self.back(0)))
        self.hook(0x559254, lambda *_: (self.listed.append(self.args(2)[1]), self.back(0, 12)))
        self.hook(0x409580, lambda *_: self.choose())
        for address in BOXES:
            self.hook(address, lambda *_: self.box())
        for address, pop in QUIET.items():
            self.hook(address, lambda *_, pop=pop: self.back(0, pop))

    def draw(self):
        self.drawn += 1
        self.back(self.case["rand"])

    def box(self):
        self.keys.append(bytes(self.cpu.mem_read(self.args(1)[0], 24)).split(b"\0")[0].decode())
        self.back(1)

    def choose(self):
        pick = self.case["pick"]
        self.back(self.listed[pick % len(self.listed)] if pick >= 0 else -1, 4)

    def run(self, case):
        self.reset()
        self.case, self.keys, self.listed, self.drawn = case, [], [], 0
        self.w(mt.HEADER, W, "<h")
        self.w(mt.HEADER + 2, H, "<h")
        self.w(mt.CURRENT, case["map"])
        self.w(way.LAST_MAP, 3, "<h")
        tiles = [bytearray(b"\2\0\0\1\0\xf0" * (W // 2 * H)) for _ in range(4)]
        at = lambda x, y: (W // 2 * y + (x >> 1)) * 6
        for i, (x, y, m, owner, has, used, live) in enumerate(case["cities"]):
            record = bytearray(92)
            struct.pack_into("<hhhI", record, 0, x, y, m, USED if used else 0)
            record[0xA] = owner
            record[0x36 + TRANSPORTER // 8] = has << TRANSPORTER % 8
            struct.pack_into("<I", record, 0x56, live * (901 + i))
            self.cpu.mem_write(CITIES + 92 * i, bytes(record))
            if live:
                tiles[m][at(x, y) + 1] |= 2
                tiles[m][at(x, y) + 5] = owner << 4
        self.w(CITY_COUNT, len(case["cities"]), "<h")
        for kind, domain, role in ((1, case["domain"], 0), (2, 0, 3), (3, 0, 1)):
            base = mt.TYPES + 40 * kind
            self.w(base + 9, domain, "<b")
            self.w(base + 0xA, 6, "<B")
            self.w(base + 0x12, role, "<b")
        self.w(0x5F5EB8, 3, "<B")
        x, y, m = case["cities"][0][:3]
        units = [(x, y, m, 1, 0, 0)] + case["others"]
        for slot, (x, y, m, owner, role, veteran) in enumerate(units):
            record = mt.UNITS + 40 * slot
            self.cpu.mem_write(record, struct.pack("<hhhH", x, y, m, 0x2000 * veteran))
            self.w(record + 8, 1 if slot == 0 else 2 if role == 3 else 3, "<B")
            self.w(record + 9, owner, "<b")
            self.w(record + 0xA, case["spent"] if slot == 0 else 0, "<B")
            self.w(record + 0x11, case["orders"] if slot == 0 else 255, "<B")
            self.cpu.mem_write(record + 0x1A, struct.pack("<hhi", -1, -1, 100 + slot))
            tiles[m][at(x, y) + 1] |= 1
        self.w(mt.UNIT_COUNT, len(units), "<h")
        for m in range(4):
            place = mt.MAPS + 0x1000 * m
            self.cpu.mem_write(place, bytes(tiles[m]))
            if m == case["map"]:
                self.w(mt.ACTIVE, place, "<I")
            self.w(mt.TABLE + 4 * m, place, "<I")
        for other in (2, 3):
            if case["war"] >> other - 2 & 1:
                self.w(TREATIES + STRIDE + 4 * other, WAR, "<I")
        self.w(way.HUMANS, 2, "<B")
        self.w(0x67A6E0, 1)
        self.w(ACTIVE, 0, "<h")
        self.call(COMMAND)
        record = mt.UNITS
        unit = [*struct.unpack("<hhh", self.cpu.mem_read(record, 6)), self.r(record + 0x11, "<B"), self.r(record + 0xA, "<B")]
        used = "".join(str(int(self.r(CITIES + 92 * i + 6, "<I") == USED)) for i in range(len(case["cities"])))
        join = lambda items: "+".join(map(str, items)) or "-"
        return f"{join(self.listed)} {join(self.keys)} {':'.join(map(str, unit))} {used} {self.drawn}"


def build(binary, count=800):
    o, rng, lines, seen = Original(binary), random.Random("city transporter"), [], Counter()
    for _ in range(count):
        case = random_case(rng)
        got = o.run(case)
        for key in got.split(" ")[1].split("+"):
            seen[key] += 1
        seen["draws"] += not got.endswith(" 0")
        seen["movement spent"] += got.split(" ")[2].split(":")[4] != str(case["spent"])
        seen["from a city without one"] += " TRANSPORT " in got and not case["cities"][0][4]
        near = sum(u[2] in (case["map"],) and u[3] != 1 and u[4] == 3 and case["war"] >> u[3] - 2 & 1 for u in case["others"])
        seen["with an enemy who could interrupt on the city's map"] += near > 0 and " TRANSPORT " in got
        rows = lambda items: ",".join(":".join(map(str, i)) for i in items) or "-"
        lines.append(" ".join((":".join(map(str, (case["map"], case["domain"], case["spent"], case["orders"], case["war"], case["pick"]))),
                               rows(case["cities"]), rows(case["others"]), got)))
    body = ("# map:domain:spent:orders:wars-with-2-and-3:pick cities(x:y:map:owner:Transporter:used:live), the unit is in the first "
            "others(x:y:map:owner:role:veteran) listed boxes unit(x:y:map:orders:spent) used draws\n" + "\n".join(lines) + "\n")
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
