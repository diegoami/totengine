#!/usr/bin/env python3
"""What a computer civ's first city gets when it is founded late (#884): the block 0x432ed5..0x43318d of the city creation
0x432810 in the unpatched civ2.bak, under Unicorn.

The block is entered with the frame the routine has there: the city's record made, the civ's count of cities raised and
the unit to build chosen. Native are the buildings 0x4300af, the improvements 0x570f40, sight 0x5711c9 and every test of a
tile. Replaced: the creation of a unit 0x56a1c0 (type, civ and place recorded) and the two calls for network games.

A context is a turn, a civ and who is a person, how many cities the civ has, the ground of the city and its neighbours,
which terrains can be irrigated, who sees which tile, what stands there already, the unit to build and the tribe's type of
Settlers, on a round or flat map, at its edges too.

  python3 tools/late_first_city_check.py --write | --check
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
VECTORS, REPORT = EVIDENCE / "late-first-city-vectors.txt", EVIDENCE / "late-first-city.json"
FROM, TO, SPAWN = 0x432ED5, 0x43318D, 0x56A1C0
COUNT, LEADER, SETTLERS = 0x5F6910, 0x5F68AE, 0x606F81
IRRIGATE = 0x5D11F6
SLOT, FRAME = 1, 0x108800
CONTEXTS = 800


class Original(air.Original):
    def __init__(self, binary):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary)
        self.spawned = None
        self.cpu.hook_add(UC_HOOK_CODE, self.spawn, begin=SPAWN, end=SPAWN)
        for address in (0x571972, 0x5719C8):
            self.cpu.hook_add(UC_HOOK_CODE, lambda cpu, *_: self._return(cpu, 0), begin=address, end=address)

    def spawn(self, cpu, *_):
        self.spawned = struct.unpack("<5i", cpu.mem_read(cpu.reg_read(self.sp) + 4, 20))
        self._return(cpu, 3)

    def run(self, c):
        from unicorn.x86_const import UC_X86_REG_EBP
        self.reset()
        self.spawned = None
        for address, value, form in ((sea.MAP_W, 20, "<h"), (sea.MAP_H, 20, "<h"), (sea.MAP_AREA, 200, "<h"), (sea.CUR_MAP, 0, "<i"),
                                     (sea.TILES, sea.TILE_BASE, "<I"), (sea.TURN, c["turn"], "<h"), (sea.HUMAN_MASK, c["humans"], "<B"),
                                     (sea.GAME_FLAGS, 0x8010 if c["flat"] else 0x10, "<H")):
            self.w(address, value, form)
        for civ in range(8):
            self.w(0x5DEAD0 + 4 * civ, sea.HEAP + 0x400 * civ, "<I")
        for terrain in range(11):
            self.w(IRRIGATE + 24 * terrain, -2 if c["watered"] >> terrain & 1 else -1, "<b")
        tiles = bytearray(1200)
        for at, terrain, improvements, seen in c["tiles"]:
            offset = sea.stored(*at) * 6
            tiles[offset], tiles[offset + 1], tiles[offset + 4] = terrain, improvements, seen
        self.cpu.mem_write(sea.TILE_BASE, bytes(tiles))
        record = bytearray(92)
        struct.pack_into("<hhh", record, 0, *c["at"], 0)
        record[10], record[11], record[0x3B] = c["civ"], 1, c["item"]
        struct.pack_into("<I", record, 86, 901)
        self.cpu.mem_write(sea.CITIES + 92 * SLOT, bytes(record))
        self.w(sea.CITY_COUNT, 8, "<h")
        self.w(COUNT + 3348 * c["civ"], c["count"], "<h")
        self.w(LEADER + 3348 * c["civ"], 5, "<h")
        self.w(SETTLERS + 300, c["settlers"], "<B")
        self.cpu.mem_write(FRAME - 0x200, bytes(0x240))
        self.w(FRAME - 0x24, SLOT, "<i")
        self.cpu.mem_write(FRAME + 8, struct.pack("<4i", *c["at"], c["civ"], 0))
        self.cpu.reg_write(self.sp, FRAME - 0x100)
        self.cpu.reg_write(UC_X86_REG_EBP, FRAME)
        self.cpu.emu_start(FROM, TO, count=2_000_000)
        assert self.cpu.reg_read(self.ip) == TO
        city = self.cpu.mem_read(sea.CITIES + 92 * SLOT, 92)
        after = self.cpu.mem_read(sea.TILE_BASE, 1200)
        changed = []
        for x, y in sea.tiles_on_map():
            offset = sea.stored(x, y) * 6
            assert all(after[offset + k] == tiles[offset + k] for k in (0, 2, 3, 5))
            if after[offset:offset + 6] != tiles[offset:offset + 6]:
                changed.append((x, y, after[offset + 1], after[offset + 4]))
        assert self.spawned is None or self.spawned[1:] == (c["civ"], *c["at"], 0)
        return city[11], bytes(city[0x36:0x3B]).hex(), self.spawned[0] if self.spawned else -1, changed


def context(number):
    rng = random.Random(f"late first city {number}")
    flat = rng.random() < 0.3
    y = rng.choice((0, 1, 2, 17, 18, 19)) if rng.random() < 0.4 else rng.randrange(3, 17)
    x = rng.choice((0, 2, 18)) + y % 2 if rng.random() < 0.4 else rng.randrange(2, 8) * 2 + y % 2
    civ = rng.randrange(1, 8)
    humans = rng.choice((0, 1 << rng.randrange(1, 8), 1 << rng.randrange(1, 8), 0x42))
    turn = rng.choice((0, 12, 39, 40, 41, 59, 60, 61, 79, 80, 100, 199, 219, 220, 240, 300, rng.randrange(500)))
    tiles = [(at, rng.randrange(11), rng.choice((0, 0, 0, 0x04, 0x08, 0x0C, 0x10, 0x40, 0x80)),
              rng.choice((0, 0, 0, 0, humans, rng.randrange(256))) | rng.randrange(2) << rng.randrange(8))
             for at in sea.tiles_on_map() if min(abs(at[0] - x), 20 - abs(at[0] - x)) + abs(at[1] - y) <= 4]
    return {"at": (x, y), "civ": civ, "humans": humans, "turn": turn, "count": rng.choice((1, 1, 1, 1, 2, 7)), "flat": flat,
            "watered": rng.randrange(1 << 11), "tiles": tiles, "item": rng.randrange(1, 20), "settlers": rng.choice((0, 0, rng.randrange(1, 20)))}


HEADER = """# tools/late_first_city_check.py: 0x432ed5..0x43318d of the city creation, a founding a line, on a 20 x 20 map.
# turn civ persons(mask) cities(of the civ, this one counted) flat x,y watered(a bit for each terrain that can be irrigated)
# unit_to_build type_of_settlers tiles(x,y,terrain,improvements,seen by; the rest bare desert that nobody sees)
# -> size buildings(record +0x36, 5 bytes) unit(created, or -1) tiles_changed(x,y,improvements,seen by)
"""


def build():
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, lines, seen = Original(binary), [], Counter()
    for number in range(CONTEXTS):
        c = context(number)
        size, buildings, unit, changed = o.run(c)
        joined = lambda rows: "+".join(",".join(map(str, r)) for r in rows) or "-"
        watered = sum(1 for x, y, improvements, _ in changed
                      if improvements != next(i for at, _, i, _ in c["tiles"] if at == (x, y)))
        lines.append(f"{c['turn']} {c['civ']} {c['humans']} {c['count']} {int(c['flat'])} {c['at'][0]},{c['at'][1]} {c['watered']} "
                     f"{c['item']} {c['settlers']} {joined((*at, t, i, s) for at, t, i, s in c['tiles'])} -> "
                     f"{size} {buildings} {unit} {joined(changed)}")
        seen["foundings"] += 1
        seen["with a larger city"] += size > 1
        seen["with a unit"] += unit >= 0
        seen["with irrigated tiles"] += watered > 0
        seen["tiles irrigated"] += watered
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "native probe", "command": "python3 tools/late_first_city_check.py --check",
              "binary_sha256": hashlib.sha256(binary).hexdigest(), "seen": dict(seen),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    return text, json.dumps(report, indent=2) + "\n"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    text, report = build()
    print(json.dumps(json.loads(report)["seen"]))
    if a.write:
        VECTORS.write_text(text)
        REPORT.write_text(report)
    if a.check and (VECTORS.read_text(), REPORT.read_text()) != (text, report):
        sys.exit("does not regenerate")


if __name__ == "__main__":
    main()
