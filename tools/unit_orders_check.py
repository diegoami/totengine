#!/usr/bin/env python3
"""Original human Fortify/Sleep commands and the per-unit order dispatch (#561).

Executes unpatched civ2.bak routines under Unicorn on synthetic contexts:

* 0x54895b, the human Fortify command on the active unit (0x60764e);
* 0x548a6e, the human Sleep (sentry) command on the active unit;
* 0x4a399a, the per-unit standing-order dispatch the human unit loop
  (0x473127) calls, for human-owned units with orders 0xff, 1, 2 and 3;
* 0x547c1d, the human Disband command (Shift+D), answering "Yes";
* 0x54884e, the human Set Home City command (H).

Original callees execute unchanged: tile terrain/improvement/owner readers
(0x5700ff, 0x570f15, 0x570169), the city/airbase tests (0x57042e, 0x5704a5),
the stack counter (0x56b64b), sentry (0x5692f7), spend-all-movement
(0x56cddc) and the movement allowance (0x568da2). Replaced callees (declared
in the report) are UI only: the tile redraw 0x467d19, the unit-panel refresh
0x4ede27 (thiscall, four arguments) and the message box 0x41b190, whose call
is recorded as the refusal. Disband and Home City also replace the dialog
0x436000 (its message key is recorded; DISBAND answers 1 = "Yes"), the unit
picture loader 0x41f4b8, the city-window query 0x411c50 (no open city
window: -1), the city-window refresh 0x4ee094, the map redraw 0x467c89 and the unit removal 0x56c376
and "go home" goto 0x4a3a6f, whose calls are recorded: the engine keeps its
own decoded removal and goto is #562.

Each case is one single-unit stack on a 20x20 map. Inputs vary terrain
(land/ocean) at the unit and its neighbours, the improvement byte (none,
city, fortress, airbase, road), the tile owner nibble, the unit domain,
the type flags (coast-bound 0x20, missile 0x1000) and its spent movement.
"""

import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

UNITS = 0x607C58
TYPES = 0x5F4700
ACTIVE = 0x60764E
HUMAN_MASK = 0x60765B
MAP_W, MAP_H, CUR_MAP, TILES = 0x6705A0, 0x6705A2, 0x6762F8, 0x5DEAA8
TILE_BASE = 0x200000
W = H = 20
SENTINEL = 0x100000
STUBS = {0x467D19: 0, 0x4EDE27: 0x10, 0x41B190: 0, 0x41F4B8: 0, 0x411C50: 0,
         0x4EE094: 4, 0x56C376: 0, 0x4A3A6F: 0, 0x436000: 0, 0x467C89: 0}
CITIES, CITY_COUNT, CITY = 0x5FD150, 0x607668, 2
NEIGHBOURS = [(1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2), (0, 0)]
SLOT, TYPE, OWNER = 3, 5, 1


class Original:
    def __init__(self, binary):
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
        self.calls = []
        self.returns = {0x411C50: 0xFFFFFFFF}
        self.keys = []
        for address, pop in STUBS.items():
            cpu.hook_add(UC_HOOK_CODE, self._stub(pop), begin=address, end=address)

    def _stub(self, pop):
        def hook(cpu, address, size, _):
            self.calls.append(address)
            esp = cpu.reg_read(self.sp)
            if address == 0x436000:
                key_va = struct.unpack("<I", cpu.mem_read(esp + 4, 4))[0]
                key = bytes(cpu.mem_read(key_va, 16)).split(b"\0")[0].decode()
                self.keys.append(key)
                cpu.reg_write(self.ax, 1 if key == "DISBAND" else 0)
            elif address in self.returns:
                cpu.reg_write(self.ax, self.returns[address])
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def w(self, address, value, fmt):
        self.cpu.mem_write(address, struct.pack(fmt, value))

    def r(self, address, fmt):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def call(self, routine, *args):
        self.calls = []
        frame = struct.pack("<I", SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(0x108000, frame)
        self.cpu.reg_write(self.sp, 0x108000)
        self.cpu.emu_start(routine, SENTINEL, count=200000)
        assert self.cpu.reg_read(self.ip) == SENTINEL, f"{routine:#x} did not return"
        return self.cpu.reg_read(self.ax)


def tile_offset(x, y):
    return ((W & ~1) * y + (x & ~1)) * 3


def setup_world(o, case):
    """Write one case's map, unit and type records."""
    o.w(0x5F5EB8, 3, "<B")  # movement quantum
    o.cpu.mem_write(0x607736, b"\xff\xff" * 28)  # no wonders
    o.w(0x607638, 0, "<H")
    for civ in range(8):
        o.cpu.mem_write(0x5F68A0 + 3348 * civ + 96, bytes(13))
    o.w(MAP_W, W, "<h")
    o.w(MAP_H, H, "<h")
    o.w(CUR_MAP, 0, "<i")
    o.w(TILES, TILE_BASE, "<I")
    tiles = bytearray(W * H * 3)
    for y in range(H):
        for x in range(y % 2, W, 2):
            off = tile_offset(x, y)
            tiles[off] = 10 if case["ocean_all"] else 2
            tiles[off + 5] = 0xF0
    x, y = case["x"], case["y"]
    for (dx, dy), land in zip(NEIGHBOURS, case["neighbour_land"]):
        off = tile_offset(x + dx, y + dy)
        tiles[off] = 2 if land else 10
    off = tile_offset(x, y)
    tiles[off] = 10 if case["ocean"] else 2
    tiles[off + 1] = case["improvement"]
    tiles[off + 5] = (case["tile_owner"] << 4) | (tiles[off + 5] & 0x0F)
    o.cpu.mem_write(TILE_BASE, bytes(tiles))
    o.cpu.mem_write(UNITS, bytes(40 * 8))
    unit = bytearray(40)
    struct.pack_into("<hh", unit, 0, x, y)
    struct.pack_into("<H", unit, 6, case["attr"])
    unit[8], unit[9], unit[10] = TYPE, OWNER, case["spent"]
    unit[17] = case["orders"]
    struct.pack_into("<hhh", unit, 0x14, case["goto"], -1, -1)
    struct.pack_into("<hh", unit, 0x1A, -1, -1)
    struct.pack_into("<I", unit, 0x1E, 77)
    o.cpu.mem_write(UNITS + 40 * SLOT, bytes(unit))
    typ = bytearray(40)
    struct.pack_into("<I", typ, 4, case["flags"])
    typ[9], typ[10], typ[14] = case["domain"], 3 * case["moves"], 10
    o.cpu.mem_write(TYPES + 40 * TYPE, bytes(typ))
    o.w(ACTIVE, SLOT, "<h")
    o.w(HUMAN_MASK, 1 << OWNER, "<B")
    typ = bytearray(o.cpu.mem_read(TYPES + 40 * TYPE, 40))
    typ[0x10], typ[0x12] = case.get("cost", 1), case.get("role", 0)
    typ[0x24] = 2 if case.get("nondisbandable") else 0
    o.cpu.mem_write(TYPES + 40 * TYPE, bytes(typ))
    unit = bytearray(o.cpu.mem_read(UNITS + 40 * SLOT, 40))
    unit[0x12] = case.get("home", 0xFF)
    o.cpu.mem_write(UNITS + 40 * SLOT, bytes(unit))
    o.w(0x5F5EBC, case.get("rows", 10), "<B")
    o.w(0x67A6E8, 1, "<i")  # act on the active unit
    o.w(0x607652, 0, "<B")  # single player
    o.w(0x67A6E0, OWNER, "<i")  # current player
    o.w(0x607657, 0, "<B")  # cheat mode off
    o.cpu.mem_write(CITIES, bytes(92 * 4))
    o.w(CITY_COUNT, 4, "<h")
    if case.get("city_record"):
        city = bytearray(92)
        struct.pack_into("<hhh", city, 0, case["x"], case["y"], 0)
        struct.pack_into("<h", city, 0x1E, case.get("shields", 0))
        struct.pack_into("<I", city, 0x56, 900)
        o.cpu.mem_write(CITIES + 92 * CITY, bytes(city))


def random_case(rng, orders):
    x = rng.randrange(4, W - 4)
    y = rng.randrange(4, H - 4)
    if (x + y) % 2:
        x += 1
    return {
        "x": x,
        "y": y,
        "ocean": rng.random() < 0.35,
        "ocean_all": rng.random() < 0.5,
        "neighbour_land": [rng.random() < 0.3 for _ in NEIGHBOURS],
        "improvement": rng.choice((0, 0x02, 0x40, 0x42, 0x10, 0x12, 0x82)),
        "tile_owner": rng.choice((OWNER, 2, 15)),
        "domain": rng.choice((0, 0, 1, 2)),
        "flags": rng.choice((0, 0x20, 0x1000, 0x1020)),
        "moves": rng.randrange(1, 4),
        "spent": rng.randrange(0, 4),
        "attr": rng.choice((0, 0x0100)),
        "orders": orders,
        "goto": rng.choice((-1, 7)),
    }


def run(binary, cases_per_command):
    o = Original(binary)
    rng = random.Random(561)
    lines = []

    def unit_state():
        base = UNITS + 40 * SLOT
        return o.r(base + 17, "<B"), o.r(base + 10, "<B"), o.r(base + 6, "<H"), o.r(base + 0x14, "<h")

    for command, routine in (("fortify", 0x54895B), ("sentry", 0x548A6E)):
        for _ in range(cases_per_command):
            case = random_case(rng, rng.choice((0xFF, 1, 2, 3)))
            setup_world(o, case)
            o.call(routine)
            refused = 0x41B190 in o.calls
            orders, spent, attr, goto = unit_state()
            lines.append(encode(command, case, (orders, spent, attr, goto, int(refused))))
    for command, routine in (("disband", 0x547C1D), ("home", 0x54884E)):
        for _ in range(cases_per_command // 2):
            case = random_case(rng, 0xFF)
            in_city = rng.random() < 0.6
            case.update({
                "ocean": False,
                "improvement": 0x02 if in_city else rng.choice((0, 0x10)),
                "tile_owner": OWNER,
                "city_record": in_city,
                "cost": rng.randrange(1, 13),
                "rows": rng.choice((5, 8, 10, 13)),
                "shields": rng.randrange(0, 300),
                "role": rng.choice((0, 1, 5, 6, 7)),
                "home": rng.choice((0xFF, 0, 2)),
                "nondisbandable": rng.random() < 0.2,
            })
            setup_world(o, case)
            o.keys = []
            o.call(routine)
            assert o.calls.count(0x56C376) <= 1
            alive = o.r(UNITS + 40 * SLOT + 0x1E, "<I")
            shields = o.r(CITIES + 92 * CITY + 0x1E, "<h")
            home = o.r(UNITS + 40 * SLOT + 0x12, "<B")
            outcome = (int(0x56C376 in o.calls), shields, home, int(0x4A3A6F in o.calls),
                       "+".join(o.keys) or "-")
            lines.append(encode_extra(command, case, outcome))
    for orders in (0xFF, 1, 2, 3):
        for _ in range(cases_per_command // 8):
            case = random_case(rng, orders)
            setup_world(o, case)
            result = o.call(0x4A399A, SLOT)
            after, spent, attr, goto = unit_state()
            lines.append(encode("dispatch", case, (after, spent, attr, goto, result & 0xFFFFFFFF)))
    return lines


FIELDS = ["ocean", "ocean_all", "improvement", "tile_owner", "domain", "flags", "moves", "spent", "attr", "orders", "goto"]


EXTRA = ["city_record", "cost", "rows", "shields", "role", "home", "nondisbandable"]


def encode_extra(command, case, outcome):
    """disband/home: inputs, then removed shields_after home_after go_home dialog_keys."""
    inputs = [str(int(case[f])) for f in EXTRA]
    return " ".join([command, *inputs, *map(str, outcome)])


def encode(command, case, outcome):
    land = "".join("1" if v else "0" for v in case["neighbour_land"])
    inputs = [str(int(case[f])) if isinstance(case[f], bool) else str(case[f]) for f in FIELDS]
    return " ".join([command, land, *inputs, *map(str, outcome)])


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=600, help="cases per command")
    args = parser.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    header = ("# command neighbour_land(9: dx,dy order of 0x5d1600/0x5d1610) " + " ".join(FIELDS)
              + " -> orders_after spent_after attr_after goto_x_after refused|dispatch_result\n"
              + "# disband|home " + " ".join(EXTRA)
              + " -> removed shields_after home_after go_home dialog_keys")
    text = header + "\n" + "\n".join(lines) + "\n"
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": {"fortify": "0x54895b", "sentry": "0x548a6e", "dispatch": "0x4a399a",
                     "disband": "0x547c1d", "home": "0x54884e"},
        "replacement_callees": {"0x467d19": "tile redraw (UI)", "0x4ede27": "unit panel refresh (UI)",
                                "0x41b190": "CANTDO message box; its call is the refusal",
                                "0x436000": "dialog; key recorded, DISBAND answers Yes",
                                "0x41f4b8": "unit picture loader (UI)",
                                "0x411c50": "city-window query: no window (-1)",
                                "0x4ee094": "city-window refresh (UI)",
                                "0x467c89": "map area redraw after the removal (UI)",
                                "0x56c376": "unit removal; its call is recorded",
                                "0x4a3a6f": "go-home goto (#562); its call is recorded"},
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
