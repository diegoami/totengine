#!/usr/bin/env python3
"""Original Go To: the per-step routine, its dispatch and the city-list command (#562, #618).

Executes unpatched civ2.bak routines under Unicorn on synthetic contexts:

* 0x4a3369, one Go To step for a unit with orders 0x0c (or the 0x1c
  variant), with the original pathfinder 0x48e615 executed unchanged;
* 0x4a399a, the per-unit standing-order dispatch, for orders 0x0c and 0x1c;
* 0x5493c7, the G command: a list of cities to go to, which on a choice
  writes the orders and destination.

The map-drag Go To (inside the map-window click handler, 0x40e81d..0x40e877:
destination words +0x14/+0x16 = the clicked tile, orders 0x0c, then one
call of 0x4a3369) is straight-line code with no branch on the unit; the
probe reproduces its three writes and then executes 0x4a3369 as that path
does ("drag" cases).

Original callees execute unchanged, including the pathfinder and its tile,
city, unit-presence and landmass readers, the x-wrap 0x566ae2, the
movement allowance 0x568da2, spend-all-movement 0x56cddc and the
adjacent-foreign-unit test 0x56b0d3 (whose calls are recorded). Replaced
callees (declared in the report): the unit move 0x54c69b (the engine keeps
its own decoded movement; the stub records the direction, applies it to the
unit's coordinates with the original direction tables and wrap when the
case allows the move, and returns 1, otherwise 0), the G
dialog object (constructor 0x557b4b, title 0x40cf20, item 0x559254 whose
city argument is recorded, run 0x409580 which returns the case's choice,
destructor 0x55822a), the unit picture 0x41f4b8, the text helpers
0x4094d0/0x4094f0/0x40cdf0/0x40ce50/0x40ce70/0x409520 (UI; the polluted-tile count
passed to 0x40cec0 and the Airport marker 0x40ce90 of each listed item are recorded),
and the city-improvement test 0x43002e (an Airport, improvement 0x20, in the case's
cities flagged with one).

Each case is a 20x20 map (wrapping, or flat when the game flag 0x8000 is
set) of land and ocean with optional roads, landmass and body numbers
(tile byte +3) filled by the probe, up to three foreign units (civ 2),
one unit of the case's domain and a destination.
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
MAP_W, MAP_H, MAP_AREA, CUR_MAP, TILES = 0x6705A0, 0x6705A2, 0x6705A4, 0x6762F8, 0x5DEAA8
GAME_FLAGS = 0x607638
TURN = 0x607648
CITIES, CITY_COUNT = 0x5FD150, 0x607668
TILE_BASE = 0x200000
HEAP = 0x300000
W = H = 20
SENTINEL = 0x100000
SLOT, TYPE = 3, 5
DX = [1, 2, 1, 0, -1, -2, -1, 0]
DY = [-1, 0, 1, 2, 1, 0, -1, -2]
# The city work area `0x5d1620`/`0x5d1650`, first twenty entries (the centre is skipped).
DX20 = [1, 2, 1, 0, -1, -2, -1, 0, 2, 2, -2, -2, 1, 3, 3, 1, -1, -3, -3, -1]
DY20 = [-1, 0, 1, 2, 1, 0, -1, -2, -2, 2, 2, -2, -3, -1, 1, 3, 3, 1, -1, -3]
MOVE, CONTINUE, STEP, STEP_DIRECTION = 0x54C69B, 0x56B0D3, 0x4A3369, 0x4A33C8
DIALOG_ITEM, DIALOG_RUN = 0x559254, 0x409580
STUBS = {
    MOVE: 0, 0x467D19: 0, 0x4EDE27: 0x10, 0x41F4B8: 0,
    0x557B4B: 4, 0x40CF20: 8, DIALOG_ITEM: 12, DIALOG_RUN: 4, 0x55822A: 0,
    0x4094D0: 0, 0x4094F0: 0, 0x40CDF0: 0, 0x40CE50: 0, 0x40CE70: 0,
    0x40CE90: 0, 0x40CEC0: 0, 0x409520: 0, 0x43002E: 0,
}
THISCALL = {0x557B4B, 0x40CF20, DIALOG_ITEM, DIALOG_RUN, 0x55822A}


class Original:
    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX, UC_X86_REG_ECX
        self.sp, self.ip, self.ax = UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX
        self.cx = UC_X86_REG_ECX
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0, 0x1000)  # FS:[0] exception-registration chain of 0x5493c7
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(0x100000, 0x10000)
        cpu.mem_map(TILE_BASE, 0x10000)
        cpu.mem_map(HEAP, 0x40000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count = struct.unpack_from("<H", binary, pe + 6)[0]
        optional = struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            offset = pe + 24 + optional + 40 * i
            _, address, size, raw = struct.unpack_from("<IIII", binary, offset + 8)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        self.pristine = bytes(cpu.mem_read(0x400000, 0x400000))
        self.calls = []
        self.moves = []
        self.items = []
        self.decor = []  # per listed city: [polluted-tile count, airport marker]
        self.pending = [0, 0]
        self.airports = set()
        self.allow_move = True
        self.choice = 0.0
        self.chosen = -1
        self.directions = []
        for address, pop in STUBS.items():
            cpu.hook_add(UC_HOOK_CODE, self._stub(address, pop), begin=address, end=address)
        for address in (CONTINUE, STEP):
            cpu.hook_add(UC_HOOK_CODE, self._watch(address), begin=address, end=address)
        cpu.hook_add(UC_HOOK_CODE, self._direction, begin=STEP_DIRECTION, end=STEP_DIRECTION)

    def _watch(self, address):
        def hook(_cpu, _address, _size, _):
            self.calls.append(address)
        return hook

    def _direction(self, cpu, _address, _size, _):
        value = cpu.reg_read(self.ax)
        self.directions.append(struct.unpack("<i", struct.pack("<I", value))[0])

    def reset(self):
        self.cpu.mem_write(0x400000, self.pristine)

    def _stub(self, address, pop):
        def hook(cpu, _address, _size, _):
            self.calls.append(address)
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<5i", cpu.mem_read(esp + 4, 20))
            result = 0
            if address == MOVE:
                result = self._move(args[0], args[1])
            elif address == 0x557B4B:
                # Constructor: an empty dialog object (its "show all" toggle at +0xfc is clear).
                cpu.mem_write(cpu.reg_read(self.cx), bytes(0x600))
            elif address == DIALOG_ITEM:
                self.items.append(args[1])
                self.decor.append(self.pending)
                self.pending = [0, 0]
            elif address == 0x40CEC0:
                self.pending[0] = args[0]  # the polluted-tile count, 0x549977
            elif address == 0x40CE90:
                self.pending[1] = 1  # the Airport marker, 0x5499e0
            elif address == 0x43002E:
                result = int(args[0] in self.airports and args[1] == 0x20)
            elif address == DIALOG_RUN:
                self.chosen = self.items[int(self.choice * len(self.items))] \
                    if self.items and self.choice < 0.85 else -1
                result = self.chosen
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def _move(self, slot, direction):
        self.moves.append(direction)
        if not self.allow_move:
            return 0
        base = UNITS + 40 * slot
        x, y = self.r(base, "<h"), self.r(base + 2, "<h")
        nx, ny = x + DX[direction], y + DY[direction]
        if not self.r(GAME_FLAGS, "<H") & 0x8000:
            nx %= W
        self.w(base, nx, "<h")
        self.w(base + 2, ny, "<h")
        return 1

    def w(self, address, value, fmt):
        self.cpu.mem_write(address, struct.pack(fmt, value))

    def r(self, address, fmt):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def call(self, routine, *args):
        self.calls, self.moves, self.items, self.directions = [], [], [], []
        self.decor, self.pending = [], [0, 0]
        self.chosen = -1
        frame = struct.pack("<I", SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(routine, SENTINEL, count=5_000_000)
        assert self.cpu.reg_read(self.ip) == SENTINEL, f"{routine:#x} did not return"
        return struct.unpack("<i", struct.pack("<I", self.cpu.reg_read(self.ax)))[0]


def stored(x, y):
    return (W // 2) * y + (x // 2)


def tiles_on_map():
    for y in range(H):
        for x in range(y % 2, W, 2):
            yield x, y


def neighbours(x, y, flat):
    for dx, dy in zip(DX, DY):
        nx, ny = x + dx, y + dy
        if not flat:
            nx %= W
        if 0 <= nx < W and 0 <= ny < H:
            yield nx, ny


def bodies(land, flat):
    """Number connected land and water bodies (tile byte +3), from 1."""
    number = {}
    next_id = 1
    for start in tiles_on_map():
        if start in number:
            continue
        kind = land[start]
        stack = [start]
        number[start] = next_id
        while stack:
            at = stack.pop()
            for n in neighbours(*at, flat):
                if n not in number and land[n] == kind:
                    number[n] = next_id
                    stack.append(n)
        next_id += 1
    return number


def random_case(rng, kind):
    flat = rng.random() < 0.2
    land_share = rng.choice((0.55, 0.75, 0.95))
    land = {t: rng.random() < land_share for t in tiles_on_map()}
    domain = rng.choice((0, 0, 0, 1, 2)) if kind != "city" else rng.choice((0, 0, 1, 2))
    at = rng.choice([t for t in tiles_on_map() if land[t] == (domain != 1)] or [(10, 10)])
    land[at] = domain != 1
    if rng.random() < 0.15:
        to = at
    else:
        to = rng.choice(list(tiles_on_map()))
    roads = {t for t in tiles_on_map() if land[t] and rng.random() < 0.2}
    human = rng.random() < 0.75 if kind == "step" else True
    return {
        "kind": kind,
        "flat": flat,
        "land": land,
        "roads": roads,
        "domain": domain,
        "moves": rng.randrange(1, 4),
        "range": rng.choice((0, 1, 2)) if domain == 2 else 0,
        "at": at,
        "to": to,
        "orders": rng.choice((0x0C, 0x0C, 0x0C, 0x1C)) if kind != "city" else 0xFF,
        "owner": 1,
        "human": human,
        "spent": rng.randrange(0, 3),
        "attr": rng.choice((0, 0x80)),
        "role": rng.choice((0, 1, 4, 5)),
        "allow_move": rng.random() < 0.85,
        "vis": rng.choice((0, 0, 9, 12)),
        "foreign": rng.sample([t for t in tiles_on_map() if t != at and t != to],
                              rng.choice((0, 0, 1, 3))),
    }


def city_sites(rng, case):
    sites = [t for t in tiles_on_map() if case["land"][t] and t != case["at"]]
    rng.shuffle(sites)
    cities = []
    for i, (x, y) in enumerate(sites[: rng.randrange(0, 5)]):
        cities.append({"x": x, "y": y, "owner": rng.choice((1, 1, 2)),
                       "known": int(rng.random() < 0.5)})
    return cities


def list_case(rng):
    """A G context with every domain on a fitting tile (native domain codes: 0 land, 1 air,
    2 sea): a ship on the water or in a coastal port, an aircraft anywhere with a range, a
    fuel count and spent movement."""
    case = random_case(rng, "city")
    case["kind"] = "list"
    flat, land = case["flat"], case["land"]
    tiles = list(tiles_on_map())
    ocean = [t for t in tiles if not land[t]]
    dry = [t for t in tiles if land[t]]
    coastal = [t for t in dry if any(not land[n] for n in neighbours(*t, flat))]
    domain = rng.choice((0, 0, 1, 1, 2, 2, 2))
    port = False
    if domain == 2:
        if ocean and (not coastal or rng.random() < 0.5):
            at = rng.choice(ocean)
        elif coastal:
            at, port = rng.choice(coastal), True
        else:
            domain = 0
    if domain == 1:
        at = rng.choice(tiles)
    if domain == 0:
        if not dry:
            land[tiles[0]] = True
            dry = [tiles[0]]
        at = rng.choice(dry)
    case.update(domain=domain, at=at, foreign=[], port=port, orders=0xFF,
                range=rng.choice((0, 1, 2, 3)) if domain == 1 else 0,
                fuel=rng.randrange(0, 4) if domain == 1 else 0,
                spent=rng.randrange(0, 10) if domain == 1 else rng.randrange(0, 3))
    if rng.random() < 0.12:
        case["vis"] = 255  # the unit byte +0x10 is unused by G: it flags 255-numbered water
    return case


def list_sites(rng, case):
    """Cities for a list context: a port city under a ship that is on land, then up to seven
    more on land tiles, leaning to the coast; owners 1 (the unit's), 2 and 3."""
    flat, land = case["flat"], case["land"]
    dry = [t for t in tiles_on_map() if land[t] and t != case["at"]]
    coastal = [t for t in dry if any(not land[n] for n in neighbours(*t, flat))]
    cities = []
    if case["port"]:
        cities.append({"x": case["at"][0], "y": case["at"][1], "owner": rng.choice((1, 1, 2)),
                       "known": int(rng.random() < 0.7)})
    for _ in range(rng.randrange(0, 8 - len(cities))):
        pool = coastal if coastal and rng.random() < 0.6 else dry
        if not pool:
            break
        t = rng.choice(pool)
        if any((c["x"], c["y"]) == t for c in cities):
            continue
        cities.append({"x": t[0], "y": t[1], "owner": rng.choice((1, 1, 2, 3)),
                       "known": int(rng.random() < 0.5)})
    return cities


def decorate(rng, case, cities):
    """Polluted tiles in and around the cities' work areas (some on city tiles, which the
    mask excludes) and Airports in some cities, own or not."""
    flat = case["flat"]
    polluted = set()
    for c in cities:
        if rng.random() < 0.25:
            continue
        reach = [(c["x"] + dx, c["y"] + dy) for dx, dy in zip(DX20, DY20)]
        reach = [(x if flat else x % W, y) for x, y in reach]
        reach = [(x, y) for x, y in reach if 0 <= x < W and 0 <= y < H]
        polluted.update(rng.sample(reach, rng.randrange(0, min(8, len(reach)) + 1)))
    for t in tiles_on_map():
        if rng.random() < 0.03:
            polluted.add(t)
    case["pollution"] = polluted
    for c in cities:
        c["airport"] = int(rng.random() < 0.4)


def setup(o, case, cities=()):
    o.reset()
    flat = case["flat"]
    o.w(0x5F5EB8, 3, "<B")
    o.cpu.mem_write(0x607736, b"\xff\xff" * 28)
    o.w(GAME_FLAGS, 0x8000 if flat else 0, "<H")
    o.w(MAP_W, W, "<h")
    o.w(MAP_H, H, "<h")
    o.w(MAP_AREA, (W // 2) * H, "<h")
    o.w(CUR_MAP, 0, "<i")
    o.w(TILES, TILE_BASE, "<I")
    o.w(TURN, 37, "<h")
    for civ in range(8):
        o.w(0x5DEAD0 + 4 * civ, HEAP + 0x400 * civ, "<I")
    number = bodies(case["land"], flat)
    if case["kind"] == "list" and case["vis"] == 255:
        # `0x4358f8` never matches a body numbered 255: number every water body so.
        number = {t: (n if case["land"][t] else 255) for t, n in number.items()}
    tiles = bytearray((W // 2) * H * 6)
    for t in tiles_on_map():
        off = stored(*t) * 6
        tiles[off] = 2 if case["land"][t] else 10
        tiles[off + 1] = (0x10 if t in case["roads"] else 0) | (
            0x80 if t in case.get("pollution", ()) else 0)
        tiles[off + 3] = number[t]
        tiles[off + 4] = 0xFF  # seen by every civ
        tiles[off + 5] = 0xF0
    o.airports = {i for i, c in enumerate(cities) if c.get("airport")}
    for city in cities:
        off = stored(city["x"], city["y"]) * 6
        tiles[off + 1] |= 0x02
        tiles[off + 5] = (city["owner"] << 4)
    for fx, fy in case["foreign"]:
        tiles[stored(fx, fy) * 6 + 1] |= 0x01
        tiles[stored(fx, fy) * 6 + 5] = (2 << 4) | (tiles[stored(fx, fy) * 6 + 5] & 0x0F)
    ax, ay = case["at"]
    tiles[stored(ax, ay) * 6 + 1] |= 0x01
    tiles[stored(ax, ay) * 6 + 5] = (case["owner"] << 4) | (tiles[stored(ax, ay) * 6 + 5] & 0x0F)
    o.cpu.mem_write(TILE_BASE, bytes(tiles))
    o.cpu.mem_write(UNITS, bytes(40 * 8))
    unit = bytearray(40)
    struct.pack_into("<hh", unit, 0, ax, ay)
    struct.pack_into("<H", unit, 6, case["attr"])
    unit[8], unit[9], unit[10] = TYPE, case["owner"], case["spent"]
    unit[0x0F] = case.get("fuel", 0)  # turns aloft, for aircraft
    unit[0x10] = case["vis"]
    unit[0x11] = case["orders"]
    unit[0x12] = 0xFF
    struct.pack_into("<hh", unit, 0x14, case["to"][0], case["to"][1])
    struct.pack_into("<hh", unit, 0x1A, -1, -1)
    struct.pack_into("<I", unit, 0x1E, 77)
    o.cpu.mem_write(UNITS + 40 * SLOT, bytes(unit))
    for i, (fx, fy) in enumerate(case["foreign"]):
        other = bytearray(40)
        struct.pack_into("<hh", other, 0, fx, fy)
        other[8], other[9], other[0x11] = TYPE + 1, 2, 0xFF
        struct.pack_into("<hh", other, 0x1A, -1, -1)
        struct.pack_into("<I", other, 0x1E, 90 + i)
        o.cpu.mem_write(UNITS + 40 * (4 + i), bytes(other))
    o.w(0x607660, 8, "<h")  # unit slots in use
    typ = bytearray(40)
    typ[9], typ[10], typ[11], typ[14] = case["domain"], 3 * case["moves"], case["range"], 10
    typ[0x12] = case["role"]
    o.cpu.mem_write(TYPES + 40 * TYPE, bytes(typ))
    o.w(ACTIVE, SLOT, "<h")
    o.w(HUMAN_MASK, (1 << case["owner"]) if case["human"] else 0, "<B")
    o.w(0x607652, 0, "<B")
    o.w(0x67A6E0, case["owner"], "<i")
    o.w(0x607657, 0, "<B")
    o.cpu.mem_write(CITIES, bytes(92 * 8))
    o.w(CITY_COUNT, 8, "<h")
    for i, city in enumerate(cities):
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, city["x"], city["y"], 0)
        rec[0x0A] = city["owner"]  # +0x0a, read by the list filter at 0x5495a2
        rec[0x0F + case["owner"]] = city["known"]
        struct.pack_into("<I", rec, 0x56, 900 + i)
        o.cpu.mem_write(CITIES + 92 * i, bytes(rec))
    o.allow_move = case["allow_move"]


def unit_state(o):
    base = UNITS + 40 * SLOT
    return {
        "x": o.r(base, "<h"), "y": o.r(base + 2, "<h"), "attr": o.r(base + 6, "<H"),
        "spent": o.r(base + 10, "<B"), "work": o.r(base + 0x0F, "<B"),
        "orders": o.r(base + 0x11, "<B"), "to": (o.r(base + 0x14, "<h"), o.r(base + 0x16, "<h")),
    }


def map_text(case):
    """One letter per on-map tile, rows y = 0.. joined by '/': o ocean, l land, r land+road;
    polluted (tile byte +1 bit 0x80): w ocean, q land, s land+road."""
    rows = []
    polluted = case.get("pollution", ())
    for y in range(H):
        row = []
        for x in range(y % 2, W, 2):
            t = (x, y)
            if not case["land"][t]:
                row.append("w" if t in polluted else "o")
            elif t in case["roads"]:
                row.append("s" if t in polluted else "r")
            else:
                row.append("q" if t in polluted else "l")
        rows.append("".join(row))
    return "/".join(rows)


def run(binary, cases):
    o = Original(binary)
    rng = random.Random(618)
    lines = []
    for kind, count in (("step", cases), ("drag", cases // 2), ("dispatch", cases // 4)):
        for _ in range(count):
            case = random_case(rng, kind)
            if kind == "drag":
                case["orders"] = rng.choice((0xFF, 1, 3))
            setup(o, case)
            result = "-"
            if kind == "drag":
                # 0x40e83b..0x40e86f: destination words, orders 0x0c, then 0x4a3369.
                base = UNITS + 40 * SLOT
                o.w(base + 0x14, case["to"][0], "<h")
                o.w(base + 0x16, case["to"][1], "<h")
                o.w(base + 0x11, 0x0C, "<B")
                o.call(STEP, SLOT)
            elif kind == "dispatch":
                result = o.call(0x4A399A, SLOT)
            else:
                o.call(STEP, SLOT)
            after = unit_state(o)
            outcome = [after["orders"], after["attr"], after["x"], after["y"], after["spent"],
                       after["work"], *after["to"], joined(o.directions), joined(o.moves),
                       int(CONTINUE in o.calls), int(STEP in o.calls), result]
            lines.append(encode(case, outcome))
    for _ in range(cases // 2):
        case = random_case(rng, "city")
        cities = city_sites(rng, case)
        setup(o, case, cities)
        o.choice = rng.random()
        o.call(0x5493C7)
        after = unit_state(o)
        outcome = [after["orders"], *after["to"], joined(o.items), o.chosen,
                   int(MOVE in o.calls), int(STEP in o.calls)]
        lines.append(encode(case, outcome, cities))
    # The list filter, with every domain on a fitting tile: fuel, then the listed slots and
    # each item's decoration. The decoration inputs come from a second generator so the
    # contexts above keep their numbers.
    deco = random.Random(623)
    for _ in range(cases):
        case = list_case(rng)
        cities = list_sites(rng, case)
        decorate(deco, case, cities)
        setup(o, case, cities)
        o.choice = 0.95
        o.call(0x5493C7)
        marks = [f"{n}{'a' if a else ''}" for n, a in o.decor]
        lines.append(encode(case, [case["fuel"], joined(o.items), o.chosen, joined(marks)],
                            cities))
    return lines


def joined(values):
    return "+".join(map(str, values)) or "-"


FIELDS = ["flat", "domain", "moves", "range", "orders", "human", "spent", "attr", "role",
          "allow_move", "vis"]


def encode(case, outcome, cities=None):
    inputs = [str(int(case[f])) for f in FIELDS]
    at = f"{case['at'][0]},{case['at'][1]}"
    to = f"{case['to'][0]},{case['to'][1]}"
    foreign = joined(f"{x},{y}" for x, y in case["foreign"])
    city_text = "-" if not cities else "+".join(
        f"{c['x']},{c['y']},{c['owner']},{c['known']},{c.get('airport', 0)}" for c in cities)
    return " ".join([case["kind"], map_text(case), at, to, *inputs, foreign, city_text,
                     *map(str, outcome)])


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=400, help="step cases (others scale)")
    args = parser.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    header = ("# kind map(rows y=0.., '/'-separated, x = y%2, y%2+2, ..; l land, r land+road, o ocean) "
              "at to " + " ".join(FIELDS) + " foreign_units(x,y|-) cities(x,y,owner,known|-)\n"
              "# step|drag|dispatch -> orders attr x y spent work goto_x goto_y "
              "pathfinder_results move_directions adjacent_test_called step_called "
              "dispatch_result\n"
              "# city -> orders goto_x goto_y listed_city_indices choice move_called step_called\n"
              "# list -> fuel listed_city_indices choice decorations (per listed city: polluted tiles around it\n"
              "# if the unit's role is 5, 'a' for an Airport in an own city; map letters w/q/s are polluted) (domain 1 air, 2 sea; ships on water or in a "
              "coastal port, aircraft anywhere; vis 255 numbers every body of water 255)")
    text = header + "\n" + "\n".join(lines) + "\n"
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": {"step": "0x4a3369", "pathfinder": "0x48e615 (executed)",
                     "dispatch": "0x4a399a", "city_list_command": "0x5493c7",
                     "map_drag": "0x40e83b..0x40e86f (writes reproduced, then 0x4a3369)"},
        "replacement_callees": {
            "0x54c69b": "unit move: direction recorded; applied with the original direction "
                        "tables and wrap when the case allows, returning 1, else 0",
            "0x557b4b/0x40cf20/0x559254/0x409580/0x55822a": "G dialog object: listed city "
                        "indices recorded; run returns the case's choice or -1",
            "0x41f4b8": "unit picture (UI)", "0x467d19": "tile redraw (UI)",
            "0x4ede27": "unit panel refresh (UI)",
            "0x4094d0/0x4094f0/0x40cdf0/0x40ce50/0x40ce70/0x409520":
                "dialog text helpers (UI)",
            "0x40cec0/0x40ce90": "item decoration: the polluted-tile count and the Airport "
                                 "marker are recorded per listed item (UI otherwise)",
            "0x43002e": "city improvement test: an Airport (0x20) in the cities the case flags",
        },
        "watched_callees": {
            "0x56b0d3": "adjacent-foreign-unit test: executed unchanged; whether it was "
                        "called is recorded",
        },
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
