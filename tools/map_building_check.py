#!/usr/bin/env python3
"""Building a transporter between maps, executed from the unpatched civ2.bak under Unicorn:

* the maps a type can build from, 0x5729e2, which fills the word 0x5f471c;
* the block 0x516d97..0x517000 of the unit AI 0x50ee31, from a hand-made frame: a computer's Settlers begin one;
* the person's command 0x5733a0 with its menus of maps and of kinds;
* the end of the work, job 11 in 0x4a2560, which writes the record and marks the tile on both maps;
* 0x572e57, which takes a transporter away again (pillage, a new city, CHANGETERRAIN).

Replaced: rand 0x5b11d0, its answers are an input and its calls are counted; the menus' boxes, whose entries are
recorded and whose answer is the first, second, ... open entry, or none in the menu of maps; sounds, redraws and what the civs remember of a tile
(0x57027a). Not reached: a link to a map that is not there, which the original takes for open. The world is that of tools/ai_map_way_check.py. The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/map_building_check.py [--check]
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
REPORT, VECTORS = EVIDENCE / "map-building.json", EVIDENCE / "map-building-vectors.txt"
FROM, BLOCK, ON, BUILDS = 0x5729E2, 0x516D97, 0x517000, 0x51B161
COMMAND, WORK, AWAY, WORK_JOB = 0x5733A0, 0x4A2560, 0x572E57, 11
CITY_COUNT = 0x607668
QUIET = {0x467C89: 0, 0x5346BE: 0, 0x4EDE27: 0x10, 0x4EE10A: 8, 0x57027A: 0, 0x486659: 0, 0x4866DC: 0, 0x558EF9: 4,
         0x557D6B: 0, 0x557623: 0}
TEXT, ENTRY, CLOSED, SHOW = 0x40CF20, 0x559254, 0x558D3B, 0x409580


def random_case(rng):
    case = way.random_case(rng)
    here, at, owner = case["map"], case["at"], case["owner"]
    case["links"] = [(a, b, 0) for a, b, _ in case["links"]]
    if rng.random() < 0.7:
        others = [m for m in range(4) if m != here]
        case["links"] = [rng.choice(((here, rng.choice(others), 0), (rng.choice(others), here, 0), case["links"][0] if case["links"] else (0, 1, 0)))
                         for _ in range(rng.choice((1, 2, 3, 6, 6, 12, 16)))]
    case["build"] = rng.choice((0, 1, 2, 3, 5, 0x3F, 0xFF, -1, rng.randrange(-32768, 32768)))
    sites = []
    for x, y, a, x2, y2, b, _ in case["sites"] + [(*at, here, *at, (here + 1) % 4, 0)] * rng.choice((0, 0, 1)):
        sites.append((x, y, a, x2, y2, b, rng.choice((-1, 0, 0, 1, 2, 2))))
    for _ in range(rng.choice((0, 0, 0, 9, 18, 30))):
        far = (at[0] + 9) % way.W, (at[1] + 8) % way.H
        sites.append((*far, rng.randrange(4), *far, rng.randrange(4), rng.choice((0, 1, 2))))
    case["sites"] = sites
    sea = rng.random() < 0.3
    for tile in case["tiles"]:
        tile[0] = (10 if sea else rng.choice((0, 2, 5, 9))) if rng.random() < 0.85 else rng.randrange(16)
        tile[1] = rng.choice((0, 0, 0, 0x10, 0x40, 4, 1, 1, 2, 0x80, 0x82, 0x42))
        tile[5] = rng.choice((owner, owner, owner, 15, rng.randrange(8))) << 4 | rng.randrange(16)
    if rng.random() < 0.7:
        case["tiles"][here][1] = rng.choice((1, 1, 5, 0x11, 0x41, 3))
    case["impassable"] = [sum(1 << t for t in range(16) if rng.random() < 0.05) for _ in range(4)]
    case["turn"] = rng.choice((0, 19, 20, 60, 150, 150, 300))
    case["family"] = rng.choice((0, 1, 2, 2))
    case["draws"] = [rng.choice((0, rng.randrange(16))) for _ in range(19)]
    case["distance"], case["own"] = rng.choice((0, 1, 2, 3, 3, 4, 5, 5, 6, 9)), int(rng.random() < 0.9)
    case["picks"] = [rng.choice((-1, 0, 0, 1, 2)), rng.randrange(3)]
    case["last"] = 3 if rng.random() < 0.8 else max(here, rng.choice((1, 2)))
    case["links"] = [(a, b, 0) for a, b, _ in case["links"] if max(a, b) <= case["last"]]
    return case


def fnv(text):
    value = 0xCBF29CE484222325
    for byte in text.encode():
        value = (value ^ byte) * 0x100000001B3 & 0xFFFFFFFFFFFFFFFF
    return f"{value:016x}"


class Original(way.Original):
    def __init__(self, binary):
        way.STOPS.pop(BLOCK, None)      # there the tool before this one ends
        super().__init__(binary)
        self.menus, self.entries, self.kinds = [], [], False
        for address, name in ((ON, "on"), (BUILDS, "builds")):
            self.hook(address, lambda *_, name=name: self._end(name))
        for address, pop in QUIET.items():
            self.hook(address, lambda *_, pop=pop: self.back(0, pop))
        self.hook(TEXT, self._text)
        self.hook(ENTRY, self._entry)
        self.hook(CLOSED, self._closed)
        self.hook(SHOW, self._show)
        self.cpu.ctl_flush_tb()

    def _text(self, *_):
        key = bytes(self.cpu.mem_read(self.args(1)[0], 24)).split(b"\0")[0]
        self.entries, self.kinds = [], {b"BUILDTRANSPORTER": False, b"BUILDTRANSPORTERTYPE": True}[key]
        self.back(0, 8)

    def _entry(self, *_):
        self.entries.append([self.args(2)[1], 1])
        self.back(0, 12)

    def _closed(self, *_):
        number = self.args(1)[0]
        next(e for e in self.entries if e[0] == number)[1] = 0
        self.back(0, 8)

    def _show(self, *_):
        self.menus.append("mk"[self.kinds] + "+".join(f"{n}.{is_open}" for n, is_open in self.entries))
        can = [n for n, is_open in self.entries if is_open]
        pick = self.case["picks"][self.kinds]
        self.back(can[pick % len(can)] if can and pick >= 0 else -1, 4)

    def setup(self, case):
        super().setup(case)
        for i in range(len(case["links"]), 16):
            self.cpu.mem_write(mt.LINKS + 3 * i, b"\xff\xff\x00")
        self.w(way.LAST_MAP, case["last"], "<h")
        base = mt.TYPES + 40 * self.kind
        self.w(base + 0x1E, case["build"], "<h")
        self.w(base + 0x12, 5, "<b")
        self.w(CITY_COUNT, 0, "<h")
        self.w(mt.UNITS + 40 * self.unit + 0x26, 0, "<B")
        self.call(FROM, self.kind)
        self.menus = []

    def flags(self, case):
        x, y = case["at"]
        offset = (way.W // 2 * y + (x >> 1)) * 6
        return ":".join(str(self.r(mt.MAPS + 0x1000 * m + offset + 1, "<B")) for m in range(4))

    def sites(self, n):
        rows = [struct.unpack("<hhbxhhbb", self.cpu.mem_read(way.SITES + 14 * i, 12)) for i in range(n)]
        return fnv(",".join(":".join(map(str, row)) for row in rows))

    def run(self, case):
        record = mt.UNITS + 40 * self_unit(case)
        self.setup(case)
        word = self.r(mt.TYPES + 40 * self.kind + 0x1C, "<H")
        for local, value in {0x168: self.unit, 0xD0: case["at"][0], 0xE4: case["at"][1], 0x10C: case["map"],
                             0x38: case["distance"], 0x3C: 7, 0x84: 7 if case["own"] else 8}.items():
            self.w(way.FRAME - local, value)
        self.cpu.reg_write(self.bp, way.FRAME)
        self.cpu.reg_write(self.sp, way.SP)
        self.cpu.emu_start(BLOCK, 0, count=5_000_000)
        assert self.stop, "the block did not come to an end"
        block = f"{self.stop}:{self.r(record + 0x11, '<B')}:{self.r(record + 0xE, '<B')}:{self.r(record + 0x26, '<B')}:{self.drawn}"
        self.setup(case)
        yes = self.call(COMMAND, self.unit, 1) & 0xFF
        command = f"{yes}:{self.r(record + 0x26, '<B')}:{'/'.join(self.menus) or '-'}"
        self.setup(case)
        # Any two maps: the work ends as the byte says.
        aim = case["noise"] % 3 << 4 | (case["map"] + 1 + case["noise"] // 3 % 3) % 4
        self.w(record + 0x26, aim, "<B")
        self.w(record + 0xF, 3, "<B")
        self.call(WORK, self.unit, WORK_JOB)
        n = self.r(way.SITE_COUNT)
        end = f"{aim}:{n}:{self.sites(n)}:{self.r(record + 0x11, '<B')}:{self.flags(case)}"
        self.setup(case)
        gone = self.call(AWAY, *case["at"], case["map"]) & 0xFF
        away = f"{gone}:{self.sites(len(case['sites']))}:{self.flags(case)}"
        return word, block, command, end, away


def self_unit(case):
    return case["noise"] % 12


def encode(case, results):
    j = lambda v: ":".join(map(str, v))
    return " ".join([
        j((case["map"], *case["at"], case["owner"], case["build"], case["family"], case["turn"], int(case["flat"]),
           case["distance"], case["own"], case["last"])), j(case["picks"]), j(case["draws"]),
        ",".join(j(s) for s in case["sites"]) or "-", ",".join(f"{a}:{b}" for a, b, _ in case["links"]) or "-",
        ",".join(bytes(t).hex() for t in case["tiles"]), j(case["impassable"]), *map(str, results)])


HEADER = ("# map:x:y:owner:field-C:family:turn:flat:own-city's-distance:it-is-the-nearest:last-map picks rand x19 "
          "transporters(x:y:map:x:y:map:byte-11) links(a:b) tile-on-maps-0..3 impassable-terrain-masks "
          "word-0x5f471c block(exit:orders:mission:byte-0x26:draws) command(yes:byte-0x26:menus-shown, m of maps, k of kinds, number.open) "
          "work's-end(byte-0x26:count:hash-of-the-records:orders:flags-on-maps-0..3) taken-away(yes:hash:flags)\n")


def build(binary, count):
    o, rng, lines, seen = Original(binary), random.Random("map building"), [], Counter()
    while len(lines) < count:
        case = random_case(rng)
        results = o.run(case)
        _, block, command, end, away = results
        seen["block: " + block.split(":")[0]] += 1
        seen["block: draws"] += not block.endswith(":0")
        seen["command: yes"] += command[0] == "1"
        seen["command: a menu"] += not command.endswith(":-")
        seen["command: two menus"] += "/" in command
        seen["work: a transporter"] += end.split(":")[4:] != [str(t[1]) for t in case["tiles"]]
        seen["taken away"] += away[0] == "1"
        lines.append(encode(case, results))
    body = HEADER + "\n".join(lines) + "\n"
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(),
              "declaration": " ".join(__doc__.split()), "contexts": count, "seen": dict(seen),
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    return json.dumps(report, indent=1) + "\n", body


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--check", action="store_true", help="fail unless the committed files regenerate")
    a = p.parse_args()
    report, body = build((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), 1500)
    for path, content in ((REPORT, report), (VECTORS, body)):
        if not a.check:
            path.write_text(content)
        elif path.read_text() != content:
            sys.exit(f"{path.name}: does not regenerate")
    print(json.loads(report)["seen"])


if __name__ == "__main__":
    main()
