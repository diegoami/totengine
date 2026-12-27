#!/usr/bin/env python3
"""Which tile a computer's city with no food to spare gets irrigated: the ring 0x47e764..0x47eb86 of the production chooser
0x47e26b in the unpatched civ2.bak, under Unicorn.

The block is entered with the frame the routine has there: the city, its owner and the food left over. Native are the question
whether a tile can be irrigated or mined (0x56cf7a, with the terrain table's results and the governments from which a
computer does it), the water beside a tile, the resource test 0x5707a6 and the improvement 0x570f40. Replaced: the two calls
for network games. No units stand on the map.

The turns the work takes stand in the table too, always another number than the government, so that nobody can take one for
the other. A context is a round or flat map with grounds, rivers, improvements and who sees them, the persons, the city's flags
and Settlers, the food left over, the civ's government, whether it knows the advance for farmland, and the terrain table.

  python3 tools/hungry_city_tile_check.py --write | --check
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
VECTORS, REPORT = EVIDENCE / "hungry-city-tile-vectors.txt", EVIDENCE / "hungry-city-tile.json"
FROM, TO, TABLE = 0x47E764, 0x47EB86, 0x5D11F0
GOVERNMENT, SETTLERS, SEED = 0x5F68BD, 0x653858, 0x6705A8
FARMLAND = 0x6076D2 + 0x46                             # who knows the advance that lets a tile be irrigated twice
SLOT, FRAME = 1, 0x108800
CONTEXTS = 1500


class Original(air.Original):
    def __init__(self, binary):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary)
        for address in (0x571972, 0x5719C8):
            self.cpu.hook_add(UC_HOOK_CODE, lambda cpu, *_: self._return(cpu, 0), begin=address, end=address)
        self.cpu.ctl_flush_tb()

    def run(self, c):
        from unicorn.x86_const import UC_X86_REG_EBP
        self.reset()
        for address, value, form in ((sea.MAP_W, 20, "<h"), (sea.MAP_H, 20, "<h"), (sea.MAP_AREA, 200, "<h"), (sea.CUR_MAP, 0, "<i"),
                                     (sea.TILES, sea.TILE_BASE, "<I"), (sea.HUMAN_MASK, c["humans"], "<B"), (SEED, c["seed"], "<H"),
                                     (sea.GAME_FLAGS, 0x8010 if c["flat"] else 0x10, "<H"), (SETTLERS, c["settlers"], "<i"),
                                     (FARMLAND, c["knows"] << c["civ"], "<B"), (GOVERNMENT + 3348 * c["civ"], c["government"], "<B")):
            self.w(address, value, form)
        for civ in range(8):
            self.w(0x5DEAD0 + 4 * civ, sea.HEAP + 0x400 * civ, "<I")
        for t, (irrigates, turns, government, mines, m_turns, m_government) in enumerate(c["table"]):
            for at, value in ((6, irrigates), (7, mines), (10, turns), (11, m_turns), (12, government), (13, m_government)):
                self.w(TABLE + 24 * t + at, value, "<b")
        tiles = bytearray([0, 0, 0, 0, 0, 0xFF] * 200)
        for at, ground, improvements, seen in c["tiles"]:
            offset = sea.stored(*at) * 6
            tiles[offset], tiles[offset + 1], tiles[offset + 4] = ground, improvements, seen
        self.cpu.mem_write(sea.TILE_BASE, bytes(tiles))
        record = bytearray(92)
        struct.pack_into("<hhhI", record, 0, *c["at"], 0, c["flags"])
        record[10], record[11] = c["civ"], 3
        struct.pack_into("<I", record, 86, 901)
        self.cpu.mem_write(sea.CITIES + 92 * SLOT, bytes(record))
        self.w(sea.CITY_COUNT, 8, "<h")
        self.cpu.mem_write(FRAME - 0x500, bytes(0x540))
        self.w(FRAME - 0x3FC, c["civ"], "<i")
        self.w(FRAME - 0x26C, c["surplus"], "<i")
        self.cpu.mem_write(FRAME + 8, struct.pack("<3i", SLOT, 0, 0))
        self.cpu.reg_write(self.sp, FRAME - 0x600)
        self.cpu.reg_write(UC_X86_REG_EBP, FRAME)
        self.cpu.emu_start(FROM, TO, count=3_000_000)
        assert self.cpu.reg_read(self.ip) == TO
        after = self.cpu.mem_read(sea.TILE_BASE, 1200)
        changed = [(x, y, after[sea.stored(x, y) * 6 + 1] & ~tiles[sea.stored(x, y) * 6 + 1]) for x, y in sea.tiles_on_map()
                   if after[sea.stored(x, y) * 6 + 1] != tiles[sea.stored(x, y) * 6 + 1]]
        assert len(changed) <= 1
        return self.r(FRAME - 0x26C, "<i"), changed[0] if changed else None


def context(number):
    rng = random.Random(f"hungry city {number}")
    y = rng.choice((0, 1, 2, 17, 18, 19)) if rng.random() < 0.3 else rng.randrange(3, 17)
    x = rng.choice((0, 2, 18)) + y % 2 if rng.random() < 0.3 else rng.randrange(2, 8) * 2 + y % 2
    civ = rng.randrange(1, 8)
    humans = rng.choice((0, 0, 1 << rng.randrange(1, 8), 1 << rng.randrange(1, 8)))
    table = []
    for _ in range(11):
        row = []
        for _ in range(2):
            government = rng.choice((0, 1, 1, 2, 3, 5, 6))
            turns = rng.choice([t for t in range(1, 13) if t != government])
            row += [rng.choice((-2, -2, -2, -1, rng.randrange(10))), turns, government]
        table.append(row)
    dry = rng.choice((0.05, 0.3))
    tiles = [(at, (10 if rng.random() < dry else rng.randrange(10)) | rng.choice((0, 0, 0, 0x80)) | rng.choice((0, 0, 0, 0x40)),
              rng.choice((0, 0, 0, 0, 0x04, 0x08, 0x0C, 0x10, 0x30, 0x40)), rng.choice((0, 0, 1 << civ, humans, rng.randrange(256))))
             for at in sea.tiles_on_map() if min(abs(at[0] - x), 20 - abs(at[0] - x)) + abs(at[1] - y) <= 7]
    return {"at": (x, y), "civ": civ, "humans": humans, "flat": rng.random() < 0.3, "seed": rng.randrange(1 << 16), "table": table,
            "tiles": tiles, "surplus": rng.choice((0, 0, 0, 0, 0, 0, 1, -1)), "settlers": rng.choice((0, 0, 0, 0, 0, 0, 1)),
            "flags": rng.choice((0, 0, 0, 0, 0x280882, 0x40)), "government": rng.randrange(7), "knows": int(rng.random() < 0.4)}


HEADER = """# tools/hungry_city_tile_check.py: 0x47e764..0x47eb86 of the production chooser, a city a line, on a 20 x 20 map.
# civ persons(mask) flat x,y seed(resources) food_left settlers city_flags government farmland(1: the civ knows it)
# table(eleven grounds: irrigating's result, turns, government, mining's result, turns, government; -2 yes, -1 no)
# tiles(x,y,ground with 0x40 no resource and 0x80 river,improvements,seen by; the rest bare desert that nobody sees)
# -> food_left_after tile_irrigated(x,y,the bits it gets, or -)
"""


def build():
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, lines, seen = Original(binary), [], Counter()
    joined = lambda rows: "+".join(",".join(map(str, r)) for r in rows)
    for number in range(CONTEXTS):
        c = context(number)
        food, tile = o.run(c)
        lines.append(f"{c['civ']} {c['humans']} {int(c['flat'])} {c['at'][0]},{c['at'][1]} {c['seed']} {c['surplus']} {c['settlers']} "
                     f"{c['flags']} {c['government']} {c['knows']} {joined(c['table'])} {joined((*at, g, i, s) for at, g, i, s in c['tiles'])} -> "
                     f"{food} {','.join(map(str, tile)) if tile else '-'}")
        seen["cities"] += 1
        seen["with a tile"] += tile is not None
        seen["on a river, without a road"] += tile is not None and tile[2] == 4
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "native probe", "command": "python3 tools/hungry_city_tile_check.py --check",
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
