#!/usr/bin/env python3
"""Original Settlers/Engineers terrain work (#560): the human job command and
the per-turn job progress, executed from unpatched civ2.bak under Unicorn.

* ``job`` cases run 0x548073(job), the human command for jobs 4..10 (fortress,
  road/railroad, irrigation, mine, transform, pollution, airbase) on the
  active unit, and record the refusal (message key), the orders and work
  counter it leaves and the tile it leaves (the command performs the first
  turn of work itself through 0x4a2560).
* ``work`` cases call 0x4a2560(unit, job), the per-turn progress the owner's
  order dispatch 0x4a399a routes orders 4..11 to, once per turn until the
  job completes (orders none), and record the turns and the final tile.
  Two-unit stacks check that units on the same job pool their work.

The terrain table 0x5d11f0 is written from the installed Original Rules.txt
in the original loader's layout (0x414229..0x414466). Original callees run
unchanged, including the tile writer 0x570f40, the terrain change 0x571096,
the water-source test 0x547f75 and the advance test 0x49c820. Replaced callees
are UI only (declared in the report): message boxes 0x41b190/0x436000 (key
recorded), the advance-required message 0x4a2510 (advance recorded), tile and
area redraws 0x467d19/0x467c89, unit-panel and city-window refreshes
0x4ede27/0x4ee10a, the messages 0x40cf90/0x435fd0 (key recorded), the city
redraw 0x5346be and the debug logger 0x45711a. Work cases use Settlers-role
units only: the command refuses others (ONLYSETTLERS), and completion clears
only role-5 units, so another unit's job would never end. The teleporter job 11 (multiple maps, #331) is excluded.
"""

import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

from unit_orders_check import (
    ACTIVE, CUR_MAP, HUMAN_MASK, MAP_H, MAP_W, SENTINEL, TILE_BASE, TILES, TYPES,
    UNITS, H, W, tile_offset,
)

TERRAIN = 0x5D11F0
COSMIC = 0x5F5EB8
CIVS = 0x5F68A0
CITIES, CITY_COUNT = 0x5FD150, 0x607668
OWNER = 1
STUBS = {
    0x41B190: 0, 0x436000: 0, 0x4A2510: 0, 0x467D19: 0, 0x467C89: 0,
    0x4EDE27: 0x10, 0x4EE10A: 0, 0x40CF90: 0, 0x435FD0: 0, 0x5346BE: 0, 0x45711A: 0,
}
JOBS = (4, 5, 6, 7, 8, 9, 10)
TERRAIN_IDS = 11


def parse_terrain(rules_text):
    """The 11 base @TERRAIN rows as the original loader stores them."""
    lines = rules_text.split("@TERRAIN", 1)[1].splitlines()[1:]
    rows = []
    for line in lines:
        if not line.strip() or line.lstrip().startswith(";"):
            continue
        if line.startswith("@") or len(rows) == TERRAIN_IDS:
            break
        data, _, comment = line.partition(";")
        rows.append(([f.strip() for f in data.split(",")], comment.strip()))
    # The executable's built-in abbreviations (0x5d11e8, 24-byte stride),
    # which the result parser 0x4904f4 matches after "no"/"yes".
    abbreviations = ["Drt", "Pln", "Grs", "For", "Hil", "Mou", "Tun", "Gla", "Swa", "Jun", "Oce"]

    def result(word):
        if word.lower() == "no":
            return -1
        if word.lower() == "yes":
            return -2
        return abbreviations.index(word)

    table = []
    for fields, _ in rows:
        n = lambda i: int(fields[i])
        row = bytearray(24)
        row[0], row[1], row[2], row[3], row[4] = n(1), n(2), n(3), n(4), n(5)
        row[5] = result(fields[14]) & 0xFF
        for k, base in enumerate((6, 10)):
            row[6 + k] = result(fields[base]) & 0xFF
            row[8 + k] = n(base + 1)
            row[0xA + k] = n(base + 2)
            row[0xC + k] = n(base + 3)
        row[0xE] = result(fields[15]) & 0xFF
        table.append(bytes(row))
    return table


class Original:
    def __init__(self, binary, terrain, cosmic):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX
        self.sp, self.ip, self.ax = UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(0x100000, 0x10000)
        cpu.mem_map(TILE_BASE, 0x10000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count = struct.unpack_from("<H", binary, pe + 6)[0]
        optional = struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            offset = pe + 24 + optional + 40 * i
            _, address, size, raw = struct.unpack_from("<IIII", binary, offset + 8)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        for i, row in enumerate(terrain):
            cpu.mem_write(TERRAIN + 24 * i, row)
        for i, value in enumerate(cosmic):
            cpu.mem_write(COSMIC + i, bytes([value]))
        self.calls, self.keys, self.advances = [], [], []
        for address, pop in STUBS.items():
            cpu.hook_add(UC_HOOK_CODE, self._stub(address, pop), begin=address, end=address)

    def _stub(self, address, pop):
        def hook(cpu, _address, _size, _):
            self.calls.append(address)
            esp = cpu.reg_read(self.sp)
            arg = lambda k: struct.unpack("<I", cpu.mem_read(esp + 4 + 4 * k, 4))[0]
            if address in (0x41B190, 0x436000, 0x40CF90, 0x435FD0):
                key = bytes(cpu.mem_read(arg(0), 20)).split(b"\0")[0].decode()
                self.keys.append(key)
                cpu.reg_write(self.ax, 0)
            elif address == 0x4A2510:
                self.keys.append(bytes(cpu.mem_read(arg(0), 20)).split(b"\0")[0].decode())
                self.advances.append(arg(1))
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def w(self, address, value, fmt):
        self.cpu.mem_write(address, struct.pack(fmt, value))

    def r(self, address, fmt):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def call(self, routine, *args):
        self.calls, self.keys, self.advances = [], [], []
        frame = struct.pack("<I", SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(0x108000, frame)
        self.cpu.reg_write(self.sp, 0x108000)
        self.cpu.emu_start(routine, SENTINEL, count=400000)
        assert self.cpu.reg_read(self.ip) == SENTINEL, f"{routine:#x} did not return"


def setup(o, case):
    o.w(MAP_W, W, "<h")
    o.w(MAP_H, H, "<h")
    o.w(CUR_MAP, 0, "<i")
    o.w(TILES, TILE_BASE, "<I")
    o.w(HUMAN_MASK, 1 << OWNER, "<B")
    o.w(0x67A6E0, OWNER, "<i")
    tiles = bytearray(W * H * 3)
    for y in range(H):
        for x in range(y % 2, W, 2):
            off = tile_offset(x, y)
            tiles[off] = case["around"]
            tiles[off + 5] = 0xF0
    x, y = case["x"], case["y"]
    for (dx, dy), terrain in zip(((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2)),
                                 case["neighbours"]):
        tiles[tile_offset(x + dx, y + dy)] = terrain
    off = tile_offset(x, y)
    tiles[off] = case["terrain"] | (0x80 if case["river"] else 0)
    tiles[off + 1] = case["improvement"]
    tiles[off + 5] = (OWNER << 4) | 0
    o.cpu.mem_write(TILE_BASE, bytes(tiles))
    # Per-civ remembered improvements (0x57008f): one byte per stored tile.
    for civ in range(8):
        o.w(0x5DEAD0 + 4 * civ, TILE_BASE + 0x2000 + 0x200 * civ, "<I")
        o.cpu.mem_write(TILE_BASE + 0x2000 + 0x200 * civ, bytes(0x200))
    for civ in range(8):
        o.cpu.mem_write(CIVS + 3348 * civ + 96, bytes(13))
    techs = bytearray(13)
    for advance in case["advances"]:
        techs[advance // 8] |= 1 << (advance % 8)
    o.cpu.mem_write(CIVS + 3348 * OWNER + 96, bytes(techs))
    o.cpu.mem_write(CITIES, bytes(92 * 4))
    o.w(CITY_COUNT, 4, "<h")
    o.cpu.mem_write(UNITS, bytes(40 * 8))
    for slot, typ in enumerate(case["units"]):
        unit = bytearray(40)
        struct.pack_into("<hh", unit, 0, x, y)
        unit[8], unit[9] = typ, OWNER
        unit[0xF] = case["counters"][slot]
        unit[0x11] = case["orders"][slot]
        unit[0x12] = 0xFF
        prev = slot - 1 if slot > 0 else -1
        nxt = slot + 1 if slot + 1 < len(case["units"]) else -1
        struct.pack_into("<hhh", unit, 0x14, -1, -1, -1)
        struct.pack_into("<hh", unit, 0x1A, prev, nxt)
        struct.pack_into("<I", unit, 0x1E, 50 + slot)
        o.cpu.mem_write(UNITS + 40 * slot, bytes(unit))
    for typ, role, flags, domain in ((0, 5, 0, 0), (1, 5, 0, 0), (2, 1, 0, 0), (3, 5, 0x20, 0)):
        record = bytearray(40)
        record[9], record[10], record[0x12], record[0x24] = domain, 3, role, flags
        o.cpu.mem_write(TYPES + 40 * typ, bytes(record))
    o.w(ACTIVE, 0, "<h")


def tile_state(o, case):
    off = TILE_BASE + tile_offset(case["x"], case["y"])
    return o.r(off, "<B"), o.r(off + 1, "<B")


def random_case(rng, job):
    x, y = rng.randrange(4, W - 4), rng.randrange(4, H - 4)
    if (x + y) % 2:
        x += 1
    terrain = rng.randrange(TERRAIN_IDS)
    improvement = rng.choice((0, 0x04, 0x08, 0x0C, 0x10, 0x30, 0x14, 0x40, 0x42, 0x80, 0x90, 0x02, 0x12))
    return {
        "job": job, "x": x, "y": y,
        "terrain": terrain,
        "river": rng.random() < 0.25,
        "improvement": improvement,
        "around": rng.choice((10, 2, 1)),
        "neighbours": [rng.choice((10, 2, 1, 1)) for _ in range(8)],
        "advances": [a for a in (7, 0x12, 0x42, 0x43, 0x46) if rng.random() < 0.6],
        "units": [rng.choice((0, 0, 1, 2, 3))],
        "orders": [0xFF],
        "counters": [0],
    }


FIELDS = ("job", "terrain", "river", "improvement", "around", "neighbours", "advances", "units", "orders", "counters")


def encode(kind, case, outcome):
    def text(v):
        if isinstance(v, bool):
            return str(int(v))
        if isinstance(v, list):
            return ",".join(str(int(e)) for e in v) or "-"
        return str(v)
    return " ".join([kind] + [text(case[f]) for f in FIELDS] + [text(v) for v in outcome])


def run(binary, terrain, cosmic, cases):
    o = Original(binary, terrain, cosmic)
    rng = random.Random(560)
    lines = []
    for job in JOBS:
        for _ in range(cases):
            case = random_case(rng, job)
            setup(o, case)
            o.call(0x548073, job)
            t, imp = tile_state(o, case)
            orders, counter = o.r(UNITS + 0x11, "<B"), o.r(UNITS + 0xF, "<b")
            lines.append(encode("job", case, [orders, counter, t, imp, "+".join(o.keys) or "-",
                                              ",".join(map(str, o.advances)) or "-"]))
    for job in JOBS:
        for _ in range(cases // 2):
            case = random_case(rng, job)
            # The command refuses transform at sea; natively a forced ocean
            # transform ORs its -1 result into the terrain byte (invalid
            # terrain 15), a state no human command can reach.
            while job == 8 and case["terrain"] == 10:
                case["terrain"] = rng.randrange(TERRAIN_IDS)
            case["units"] = [rng.choice((0, 0, 1, 3))]
            if rng.random() < 0.4:
                case["units"].append(rng.choice((0, 1, 2, 3)))
                case["orders"].append(rng.choice((job, job, 0xFF)))
                case["counters"].append(rng.randrange(0, 4))
            case["orders"][0] = job
            setup(o, case)
            turns = 0
            while o.r(UNITS + 0x11, "<B") == job and turns < 80:
                o.call(0x4A2560, 0, job)
                turns += 1
            t, imp = tile_state(o, case)
            after = [o.r(UNITS + 40 * s + 0x11, "<B") for s in range(len(case["units"]))]
            counters = [o.r(UNITS + 40 * s + 0xF, "<b") for s in range(len(case["units"]))]
            lines.append(encode("work", case, [turns, t, imp, ",".join(map(str, after)),
                                               ",".join(map(str, counters))]))
    return lines


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=160, help="job cases per job")
    args = parser.parse_args()
    home = Path(os.environ["CIVTOT_HOME"])
    binary = (home / "civ2.bak").read_bytes()
    rules = (home / "Original" / "Rules.txt").read_text(encoding="latin-1")
    terrain = parse_terrain(rules)
    cosmic_rows = rules.split("@COSMIC", 1)[1].split("\n@", 1)[0].splitlines()[1:]
    cosmic = [int(l.split(";")[0]) for l in cosmic_rows if l.strip() and l.strip()[0].isdigit()][:22]
    lines = run(binary, terrain, cosmic, args.cases)
    table = " ".join(
        ",".join(str(struct.unpack("b", row[k:k + 1])[0]) for k in (0, 5, 6, 7, 0xA, 0xB))
        for row in terrain)
    header = ("# terrain-table move,transform,irrigation,mine,irrigation_turns,mine_turns: " + table
              + f" transform_base {cosmic[12]}\n"
              + "# kind " + " ".join(FIELDS)
              + " -> job: orders counter terrain improvements keys advances_asked"
              + " | work: turns terrain improvements orders_after counters_after\n"
              + "# units: type 0 Settlers (role 5), 1 Engineers (type id 1), 2 non-settler,"
              + " 3 role 5 with @UNITS_ADVANCED G 0x20; slot 0 is the active unit")
    text = header + "\n" + "\n".join(lines) + "\n"
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "rules_sha256": hashlib.sha256(rules.encode("latin-1")).hexdigest(),
        "routines": {"job_command": "0x548073", "job_progress": "0x4a2560"},
        "replacement_callees": {
            "0x41b190": "message box (key recorded)", "0x436000": "dialog (key recorded, answers 0)",
            "0x4a2510": "advance-required message (key and advance recorded)",
            "0x467d19": "tile redraw (UI)", "0x467c89": "area redraw (UI)",
            "0x4ede27": "unit panel refresh (UI)", "0x4ee10a": "city window refresh (UI)",
            "0x40cf90": "message (key recorded)", "0x435fd0": "message (key recorded)",
            "0x5346be": "city redraw (UI)", "0x45711a": "debug logger"},
        "cases": len(lines),
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "vectors_sha256")}))


if __name__ == "__main__":
    main()
