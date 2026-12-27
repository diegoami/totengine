#!/usr/bin/env python3
"""Where a computer's caravan on a ship steps ashore: the ring 0x510793..0x510983 of the unit AI 0x50ee31 in the unpatched
civ2.bak, under Unicorn.

The block is entered with the frame the routine has there: the unit's slot, civ and place and the number of its own sea. Every
test of a tile is native. A context is a map with grounds, landmasses and which grounds a unit cannot land on, which
landmasses count for the civ (0x5f7170), what each civ has on the mover's own sea (0x5f6f70) and whether the unit's type
stands anywhere, on a round or flat map, at its edges too.

  python3 tools/caravan_ashore_check.py --write | --check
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

import air_units_check as air
import sea_transport_check as sea

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
VECTORS, REPORT = EVIDENCE / "caravan-ashore-vectors.txt", EVIDENCE / "caravan-ashore.json"
FROM, ASHORE, LAND_PATH = 0x510793, 0x510983, 0x5109A1
OWN, SIZES, LANDING, TYPES = 0x5F7170, 0x5F6F70, 0x66F8C6, 0x5F4700
SLOT, TYPE, FRAME, OCEAN = 3, 49, 0x108800, 10
CONTEXTS = 1200


class Original(air.Original):
    def run(self, c):
        from unicorn.x86_const import UC_X86_REG_EBP
        self.reset()
        for address, value, form in ((sea.MAP_W, 20, "<h"), (sea.MAP_H, 20, "<h"), (sea.MAP_AREA, 200, "<h"), (sea.CUR_MAP, 0, "<i"),
                                     (sea.TILES, sea.TILE_BASE, "<I"), (sea.GAME_FLAGS, 0x8010 if c["flat"] else 0x10, "<H")):
            self.w(address, value, form)
        for terrain in range(11):
            self.w(LANDING + 24 * terrain, -2 if c["barred"] >> terrain & 1 else 0, "<b")
        self.w(TYPES + 40 * TYPE + 0x24, 0x10 if c["anywhere"] else 0, "<B")
        tiles = bytearray([OCEAN, 0, 0, 0, 0, 0xFF] * 200)
        for at, terrain, land in c["tiles"]:
            offset = sea.stored(*at) * 6
            tiles[offset], tiles[offset + 3] = terrain, land
        self.cpu.mem_write(sea.TILE_BASE, bytes(tiles))
        unit = bytearray(40)
        struct.pack_into("<hh", unit, 0, *c["at"])
        unit[8], unit[9], unit[17] = TYPE, c["civ"], 255
        struct.pack_into("<I", unit, 30, 77)
        self.cpu.mem_write(sea.UNITS + 40 * SLOT, bytes(unit))
        for land in range(8):
            self.w(OWN + 3348 * c["civ"] + land, c["own"][land], "<B")
        for civ in range(8):
            self.w(SIZES + 3348 * civ + c["sea"], c["sizes"][civ], "<B")
        self.cpu.mem_write(FRAME - 0x300, bytes(0x340))
        for local, value in ((0x168, SLOT), (0x180, c["civ"]), (0xD0, c["at"][0]), (0xE4, c["at"][1]), (0xFC, c["sea"])):
            self.w(FRAME - local, value, "<i")
        self.cpu.reg_write(self.sp, FRAME - 0x400)
        self.cpu.reg_write(UC_X86_REG_EBP, FRAME)
        self.stopped = None
        self.cpu.emu_start(FROM, ASHORE, count=2_000_000)
        at = self.cpu.reg_read(self.ip)
        assert at in (ASHORE, LAND_PATH), hex(at)
        return self.r(FRAME - 0x160, "<i") if at == ASHORE else -1

    def __init__(self, binary):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary)
        self.cpu.hook_add(UC_HOOK_CODE, lambda cpu, *_: cpu.emu_stop(), begin=LAND_PATH, end=LAND_PATH)
        self.cpu.ctl_flush_tb()


def context(number):
    rng = random.Random(f"caravan ashore {number}")
    y = rng.choice((0, 1, 18, 19)) if rng.random() < 0.4 else rng.randrange(3, 17)
    x = rng.choice((0, 18)) + y % 2 if rng.random() < 0.4 else rng.randrange(2, 8) * 2 + y % 2
    water = rng.choice((0.2, 0.5, 0.8))
    tiles = []
    for at in sea.tiles_on_map():
        if at != (x, y) and min(abs(at[0] - x), 20 - abs(at[0] - x)) + abs(at[1] - y) <= 4 and rng.random() > water:
            tiles.append((at, rng.randrange(10), rng.randrange(1, 8)))
    few = rng.random() < 0.3
    return {"at": (x, y), "civ": rng.randrange(1, 8), "flat": rng.random() < 0.3, "sea": rng.randrange(1, 8), "tiles": tiles,
            "barred": rng.choice((0, 0, rng.randrange(1 << 10))), "anywhere": rng.random() < 0.15,
            "own": [rng.choice((0, 0, 1, 3)) for _ in range(8)],
            "sizes": [rng.choice((0, 0, 0, 0, 1)) if few else rng.choice((0, 1, 9, 200)) for _ in range(8)]}


HEADER = """# tools/caravan_ashore_check.py: 0x510793..0x510983 of the unit AI, a caravan on the sea a line, on a 20 x 20 map.
# civ flat x,y sea(the landmass number of its own tile) barred(a bit for each ground no unit lands on) anywhere(its type may)
# own(by landmass 0-7: 0x5f7170) sizes(by civ, on its own sea: 0x5f6f70) tiles(x,y,ground,landmass; the rest ocean)
# -> the neighbour it goes to, or -1: the land path 0x5109a1
"""


def build():
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, lines, seen = Original(binary), [], Counter()
    for number in range(CONTEXTS):
        c = context(number)
        answer = o.run(c)
        joined = "+".join(f"{at[0]},{at[1]},{t},{land}" for at, t, land in c["tiles"]) or "-"
        dotted = lambda row: ".".join(map(str, row))
        lines.append(f"{c['civ']} {int(c['flat'])} {c['at'][0]},{c['at'][1]} {c['sea']} {c['barred']} {int(c['anywhere'])} "
                     f"{dotted(c['own'])} {dotted(c['sizes'])} {joined} -> {answer}")
        seen["contexts"] += 1
        seen["ashore"] += answer >= 0
        seen["not to the first neighbour"] += answer > 0
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "native probe", "command": "python3 tools/caravan_ashore_check.py --check",
              "binary_sha256": hashlib.sha256(binary).hexdigest(), "seen": dict(seen),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    return text, json.dumps(report, indent=2) + "\n"


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    text, report = build()
    print(json.loads(report)["seen"])
    if a.write:
        VECTORS.write_text(text)
        REPORT.write_text(report)
    elif a.check and (VECTORS.read_text(), REPORT.read_text()) != (text, report):
        sys.exit("the evidence differs")


if __name__ == "__main__":
    main()
