#!/usr/bin/env python3
"""Original pollution and global warming (W05, #23): six routines executed from the unpatched
civ2.bak under Unicorn on small synthetic maps.

* `shield`  0x4c3919(city): the city's pollution intensity (0x653804), with its divisor
            (0x653878) and population factor (0x653844), from the shields in the workspace;
* `city`    0x4ca17c(city): the pollution risk, the one candidate tile, the placement 0x570aba,
            and the Nuclear Plant's meltdown with the real blast 0x570b62;
* `tally`   0x4c109f(city): the count of polluted tiles a computer civ's city sees (0x607660);
* `update`  0x46fa3e(): the warming pressure of one to four maps (0x607784/0x607788/0x60778c/
            0x607794 behind the live copies 0x60765e..0x607662), the real map switch 0x56e2c3;
* `warm`    0x46fa3e() on one map whose pressure is about to overflow, with the terrain pass;
* `terrain` 0x46f6a7(severity, map): the terrain pass alone.

Original callees run unchanged: tile and city accessors and setters, the improvement, advance
and wonder tests, the clamps, the blast, the placement, the CRT rand() 0x5b11d0 (seeded from
the case). Replaced (declared in the report): notices, view and window calls, the blast's
animation, the redraws, the picture loop of the map switch and, in `shield` alone, the shield
waste 0x4c35a2 that runs after the intensity is stored. In `update` the terrain pass is recorded,
not run. The vectors hold synthetic maps and numbers only.

  CIVTOT_HOME=... python3 tools/pollution_check.py --report docs/evidence/pollution.json \\
      --vectors docs/evidence/pollution-vectors.txt
"""

import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

SHIELD, CITY, TALLY = 0x4C3919, 0x4CA17C, 0x4C109F
UPDATE, TERRAIN, BLAST = 0x46FA3E, 0x46F6A7, 0x570B62
CITIES, CIVS, CIV_SIZE = 0x5FD150, 0x5F68A0, 3348
SHIELDS, INTENSITY, FACTOR, DIVISOR = 0x65384C, 0x653804, 0x653844, 0x653878
PRESSURE, EVENTS, TALLIES, POLLUTED = 0x607784, 0x607788, 0x60778C, 0x607794
LIVE = (0x60765E, 0x60765F, 0x607660, 0x607662)
CURRENT_MAP, LAST_MAP, RAND_STATE, IMPASSABLE = 0x6762F8, 0x6705AE, 0x5E2590, 0x66F8C6
WONDERS, HOOVER = 0x607736, 22
TILE_BASE, KNOWN_BASE, SENTINEL = 0x200000, 0x210000, 0x100000
OCEAN = 10
KINDS = (("shield", 300), ("city", 800), ("tally", 150), ("update", 350), ("warm", 100),
         ("terrain", 300))
# address -> (event name, arguments recorded, bytes the callee pops)
NOTES = {
    0x40D5E0: ("CENTER", 2, 8), 0x4C52EC: ("NOTICE", 2, 0), 0x40D7E7: ("SHOW", 3, 0),
    0x540633: ("BLAST", 2, 0), 0x4CBC30: ("CITYNOTICE", 2, 0), 0x40CF90: ("BOX", 1, 0),
    0x467D19: ("DRAW", 2, 0),
}
SILENT = {0x467C89: 0, 0x577774: 0}  # redraw, window refresh: address -> bytes popped
KEYED = ("NOTICE", "CITYNOTICE", "BOX")  # the first argument is a text key


class Original:
    """civ2.bak in the emulator. tools/pollution_editions_check.py runs the same contexts in MGE
    through a subclass: every address of this file goes through `at`."""

    notes, silent, waste, warming, skip = NOTES, SILENT, 0x4C35A2, TERRAIN, (0x56E76E, 0x56E861)
    window = (0x5CC000, 0xC0000)

    def at(self, address):
        return address

    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EIP, UC_X86_REG_ESP
        self.sp, self.ip, self.ax = UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(0x100000, 0x10000)
        cpu.mem_map(TILE_BASE, 0x20000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count = struct.unpack_from("<H", binary, pe + 6)[0]
        optional = struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            _, address, size, raw = struct.unpack_from("<IIII", binary, pe + 32 + optional + 40 * i)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        # The original's own data (tables, the replaced globals) is restored before every case.
        self.data = bytes(cpu.mem_read(*self.window))
        self.events, self.gross, self.replace = [], None, set()

        def hook(address, action):
            cpu.hook_add(UC_HOOK_CODE, action, begin=address, end=address)

        for address, note in self.notes.items():
            hook(address, self._note(*note))
        for address, pop in self.silent.items():
            hook(address, lambda _c, _a, _s, _u, pop=pop: self.back(0, pop))
        if self.skip:  # the picture loop of the map switch
            hook(self.skip[0], lambda c, _a, _s, _u: c.reg_write(self.ip, self.skip[1]))
        hook(self.waste, self._waste)
        hook(self.warming, self._pass)

    def back(self, value, pop=0):
        esp = self.cpu.reg_read(self.sp)
        self.cpu.reg_write(self.ax, value & 0xFFFFFFFF)
        self.cpu.reg_write(self.sp, esp + 4 + pop)
        self.cpu.reg_write(self.ip, struct.unpack("<I", self.cpu.mem_read(esp, 4))[0])

    def args(self, n):
        return struct.unpack(f"<{n}i", self.cpu.mem_read(self.cpu.reg_read(self.sp) + 4, 4 * n))

    def _note(self, name, n, pop):
        def hook(cpu, _address, _size, _):
            values = list(self.args(n))
            if name in KEYED:
                values[0] = bytes(cpu.mem_read(values[0], 32)).split(b"\0")[0].decode("latin1")
            self.events.append(":".join(map(str, [name] + values)))
            self.back(0, pop)
        return hook

    def _waste(self, _cpu, _address, _size, _):
        self.gross = self.r(SHIELDS, "<i")
        self.back(0)

    def _pass(self, _cpu, _address, _size, _):
        self.events.append("EVENT:%d:%d" % self.args(2))
        if TERRAIN in self.replace:
            self.back(0)

    def put(self, address, data):
        self.cpu.mem_write(self.at(address), data)

    def get(self, address, size):
        return bytes(self.cpu.mem_read(self.at(address), size))

    def w(self, address, value, fmt="<i"):
        self.put(address, struct.pack(fmt, value))

    def r(self, address, fmt="<i"):
        return struct.unpack(fmt, self.get(address, struct.calcsize(fmt)))[0]

    def reset(self):
        self.cpu.mem_write(self.window[0], self.data)
        self.events, self.gross, self.replace = [], None, set()

    def call(self, routine, *args):
        self.events = []
        self.cpu.mem_write(0x10F000, struct.pack(f"<I{len(args)}i", SENTINEL, *args))
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(self.at(routine), SENTINEL, count=20_000_000)
        assert self.cpu.reg_read(self.ip) == SENTINEL, f"{routine:#x} did not return"


# ---- cases: plain dictionaries of numbers and byte lists, written to the vectors as they are ----

def a_map(rng, w, h, sea, clean=0.55):
    n = w // 2 * h
    return {
        "w": w, "h": h, "flat": int(rng.random() < 0.25),
        "ter": [OCEAN if rng.random() < sea else rng.choice((0, 1, 2, 3, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9))
                for _ in range(n)],
        "imp": [0 if rng.random() < clean else rng.randrange(256) & ~3 if rng.random() < 0.6
                else rng.choice((0x04, 0x08, 0x0C, 0x80, 0x84, 0x42, 0xC2, 0x40, 0x30)) for _ in range(n)],
        "vis": [rng.randrange(256) for _ in range(n)],
        "own": [rng.choice((15, 15, 15, 0, 1, 2, 3, 7)) for _ in range(n)],
    }


def a_tile(rng, case):
    y = rng.randrange(case["h"])
    return rng.randrange(case["w"] // 2) * 2 + (y & 1), y


def place(case, x, y):
    return y * (case["w"] // 2) + x // 2


def case_shield(rng):
    return {"owner": rng.choice((0, 1, 2, 3, 5, 7)), "size": rng.choice((1, 3, 8, 15, 40, 127, 128, 200, 255)),
            "shields": rng.choice((0, 1, 19, 20, 21, 39, 40, 41, 60, 62, 63, rng.randrange(400), rng.randrange(400))),
            "buildings": sum(1 << b for b in (13, 15, 16, 18, 19, 20, 21, 22, 29)
                             if rng.random() < (0.2 if b in (13, 29, 18) else 0.35)),
            "advances": sum(1 << a for a in (5, 26, 32, 37, 48, 62, 74) if rng.random() < 0.5),
            "hoover": rng.choice((0, 0, 1, 2))}


def case_city(rng):
    case = a_map(rng, rng.choice((8, 10, 12, 14)), rng.randrange(6, 13), rng.choice((0.1, 0.3, 0.6)), 0.7)
    x, y = a_tile(rng, case)
    owner = rng.randrange(1, 8)
    cities = [[x, y, owner, rng.choice((1, 2, 3, 8, 13, 40, 127))]]
    for _ in range(rng.choice((0, 0, 1, 2))):
        at = a_tile(rng, case)
        if all(tuple(c[:2]) != at for c in cities):
            cities.append([*at, rng.randrange(1, 8), rng.choice((1, 2, 5, 12, 31))])
    for c in cities:
        i = place(case, *c[:2])
        case["ter"][i] = rng.randrange(10)
        case["imp"][i] = 0x02 | rng.choice((0, 0, 0, 0x30, 0x0C, 0x80))
        case["own"][i] = c[2] if rng.random() < 0.85 else 15
    plant = rng.random() < 0.6
    difficulty = rng.choice((0, 1, 2, 3, 4, 5, 5, 6, 7))
    case.update({
        "cities": cities, "difficulty": difficulty,
        "acquired": rng.choice((0, 10, 40, 60, 85, 101, 102, 103, 127, 128, 150, 254, 255)),
        "intensity": rng.choice((-20, -1, 0, 1, 5, 20, 40, 64, 100, 126, 127, 128, 200, 300, 0x3FFFFFFF, 0x40000000)),
        "flags": rng.choice((0, 0, 0x80, 0x80)), "scenario": rng.choice((0, 0x40, 0xBF, 0x40)),
        "buildings": (1 << 21 if plant else 0) | (1 << 29 if rng.random() < 0.3 else 0) | rng.choice((0, 1 << 1, 1 << 20)),
        "cityflags": rng.choice((0, 1, 1, 1, 3, 2, 0x10001)),
        "advances": (1 << 32 if rng.random() < 0.2 else 0) | rng.choice((0, 1 << 31, 1 << 33)),
        "impassable": rng.randrange(1 << 10) & rng.randrange(1 << 10) if rng.random() < 0.4 else 0,
        "quiet": rng.choice((0, 0, 1)), "options": rng.choice((0, 0, 0x100, 0xFEFF)),
        "observer": rng.choice((owner, rng.randrange(1, 8))), "polluted": rng.choice((0, 3, 32767)),
        "seed": rng.randrange(1 << 31), "memory": [rng.randrange(256) for _ in range(7)]})
    return case


def case_tally(rng):
    case = a_map(rng, rng.choice((6, 8, 10, 12)), rng.randrange(5, 12), 0.3, 0.3)
    x, y = a_tile(rng, case)
    case["imp"][place(case, x, y)] = rng.choice((0x02, 0x82, 0x80))
    owner = rng.randrange(1, 8)
    case.update({"cities": [[x, y, owner, 4]], "humans": rng.choice((0, 2, 1 << owner, 0xFE & ~(1 << owner), 0xFE)),
                 "processing": rng.choice((0, 1, 1, 1)), "tally": rng.choice((0, 5, -3, 32766))})
    return case


def counters(rng, wild=0.15):
    if rng.random() < wild:
        return [rng.randrange(-128, 128), rng.randrange(-128, 128), rng.randrange(-32768, 32768),
                rng.randrange(-32768, 32768)]
    return [rng.choice((0, 5, 10, 11, 11, 12, 13, 13, 15, 16, 17, 40, 98, 99, 127)), rng.choice((0, 0, 1, 2, 3, 5, 9)),
            rng.choice((0, 0, 1, 2, 5, 9, 30, -3, -5)), rng.choice((0, 2, 3, 6, 7, 8, 9, 12, 15, 20, 40, 90, 200))]


def case_update(rng):
    maps = rng.choice((1, 1, 2, 3, 4))
    cities = [[rng.randrange(maps), int(rng.random() < 0.85), int(rng.random() < 0.6)]
              for _ in range(rng.randrange(9))]  # map, alive, Solar Plant
    return {"current": rng.randrange(maps), "live": counters(rng), "maps": [counters(rng) for _ in range(maps)],
            "humans": rng.choice((0, 1, 2, 2, 6, 14, 0xFF, 0x82)), "quiet": rng.choice((0, 0, 0, 1)), "plants": cities}


def case_terrain(rng):
    case = a_map(rng, rng.choice((6, 8, 10)), rng.randrange(5, 11), rng.choice((0.1, 0.3, 0.45, 0.6)), 0.3)
    n = len(case["ter"])
    case.update({"severity": rng.choice((0, 0, 0, 1, 2, 2, 3, 4, 4, 5, 6, 6, 7, 8, -1, -128)),
                 "known": [rng.choice((0, 0, 0x04, 0x08, 0x0C, 0x30, 0x80, rng.randrange(256))) for _ in range(7 * n)],
                 "observer": rng.randrange(1, 8), "quiet": rng.choice((0, 1))})
    return case


def case_warm(rng):
    case = case_terrain(rng)
    del case["severity"]
    case["live"] = [rng.choice((15, 16, 17, 40)), rng.randrange(0, 8), rng.choice((0, 4, 7)), rng.choice((5, 20, 30, 60))]
    case["humans"] = rng.choice((2, 2, 6))
    return case


CASES = {"shield": case_shield, "city": case_city, "tally": case_tally, "update": case_update,
         "warm": case_warm, "terrain": case_terrain}


# ---- the native world of a case ----

def put_map(o, case, rng):
    w, h, n = case["w"], case["h"], len(case["ter"])
    for address, value in ((0x6705A0, w), (0x6705A2, h), (0x6705A4, n), (LAST_MAP, 0)):
        o.w(address, value, "<h")
    o.w(0x607638, 0x8000 if case["flat"] else 0, "<H")
    o.w(CURRENT_MAP, 0)
    o.w(0x5DEAA8, TILE_BASE)
    o.w(0x6762E8, TILE_BASE)
    tiles = bytearray()
    for i in range(n):  # the upper bits of byte 0, bytes 2 and 3 and byte 5's low half must survive
        tiles += bytes((case["ter"][i] | rng.randrange(16) << 4, case["imp"][i], rng.randrange(256),
                        rng.randrange(1, 60), case["vis"][i], case["own"][i] << 4 | rng.randrange(16)))
    o.put(TILE_BASE, bytes(tiles))
    known = case.get("known") or [b for b in case.get("memory", [0] * 7) for _ in range(n)]
    for civ in range(1, 8):
        base = KNOWN_BASE + 0x400 * civ
        o.w(0x5DEAD0 + 4 * civ, base)
        o.w(0x676318 + 4 * civ, base)
        o.put(base, bytes(known[(civ - 1) * n:civ * n]))
    for terrain in range(16):
        o.w(IMPASSABLE + 24 * terrain, -2 if case.get("impassable", 0) >> terrain & 1 else -1, "<b")
    o.w(0x67A6E0, case.get("observer", 1))
    o.w(0x6031B8, case.get("quiet", 0), "<h")
    return bytes(tiles), known


def put_city(o, slot, x, y, owner, size, buildings=0, flags=0, where=0, alive=True):
    base = CITIES + 92 * slot
    o.put(base, bytes(92))
    for offset, value, fmt in ((0, x, "<h"), (2, y, "<h"), (4, where, "<h"), (6, flags, "<I"),
                               (0x0A, owner, "<B"), (0x0B, size, "<B"), (0x56, 100 + slot if alive else 0, "<I")):
        o.w(base + offset, value, fmt)
    o.put(base + 0x36, buildings.to_bytes(5, "little"))


def advances(o, civ, bits):
    o.put(CIVS + CIV_SIZE * civ + 0x60, bits.to_bytes(13, "little"))


def changes(o, case, before):
    """What changed on the map, as index:value lists; anything else changing is an error."""
    tiles, known = before
    n = len(case["ter"])
    now = o.get(TILE_BASE, 6 * n)
    out = {"ter": [], "imp": [], "own": [], "known": []}
    for i in range(n):
        a, b = tiles[6 * i:6 * i + 6], now[6 * i:6 * i + 6]
        assert a[0] >> 4 == b[0] >> 4 and a[2:5] == b[2:5] and a[5] & 15 == b[5] & 15, (i, a, b)
        for key, old, new in (("ter", a[0] & 15, b[0] & 15), ("imp", a[1], b[1]), ("own", a[5] >> 4, b[5] >> 4)):
            if old != new:
                out[key].append(f"{i}:{new}")
    for civ in range(1, 8):
        for i, value in enumerate(o.get(KNOWN_BASE + 0x400 * civ, n)):
            if value != known[(civ - 1) * n + i]:
                out["known"].append(f"{(civ - 1) * n + i}:{value}")
    return {k: ",".join(v) or "-" for k, v in out.items()}


def live(o):
    return [o.r(a, f) for a, f in zip(LIVE, ("<b", "<b", "<h", "<h"))]


def put_counters(o, case, maps):
    for a, f, value in zip(LIVE, ("<b", "<b", "<h", "<h"), case["live"]):
        o.w(a, value, f)
    for i, row in enumerate(maps):
        for base, f, size, value in zip((PRESSURE, EVENTS, TALLIES, POLLUTED), ("<b", "<b", "<h", "<h"), (1, 1, 2, 2), row):
            o.w(base + size * i, value, f)


def get_counters(o, count):
    return [[o.r(base + size * i, f) for base, f, size in
             zip((PRESSURE, EVENTS, TALLIES, POLLUTED), ("<b", "<b", "<h", "<h"), (1, 1, 2, 2))] for i in range(count)]


def run_case(o, kind, case, rng):
    o.reset()
    o.w(0x607652, 0, "<B")
    if kind == "shield":
        put_city(o, 1, 2, 2, case["owner"], case["size"], case["buildings"])
        put_city(o, 2, 4, 4, 6, 5)
        advances(o, case["owner"], case["advances"])
        o.put(WONDERS, b"\xff\xff" * 28)
        o.w(WONDERS + 2 * HOOVER, case["hoover"] or -1, "<h")
        o.put(0x5F5C18, b"\xff" * 28)  # no wonder expires
        o.w(SHIELDS, case["shields"])
        o.call(SHIELD, 1)
        return {"gross": o.gross, "divisor": o.r(DIVISOR), "factor": o.r(FACTOR), "intensity": o.r(INTENSITY)}
    if kind == "city":
        before = put_map(o, case, rng)
        for i, c in enumerate(case["cities"]):
            put_city(o, 1 + i, *c, *((case["buildings"], case["cityflags"]) if i == 0 else ()))
        o.w(0x607668, 1 + len(case["cities"]), "<h")
        owner = case["cities"][0][2]
        advances(o, owner, case["advances"])
        o.w(CIVS + CIV_SIZE * owner + 24, case["acquired"], "<B")
        for address, value, fmt in ((0x607658, case["difficulty"], "<B"), (0x607640, case["flags"], "<H"),
                                    (0x607642, case["options"], "<H"), (0x5F5E50, case["scenario"], "<h"),
                                    (INTENSITY, case["intensity"], "<i"), (LIVE[3], case["polluted"], "<h"),
                                    (RAND_STATE, case["seed"], "<I")):
            o.w(address, value, fmt)
        o.call(CITY, 1)
        events = [e for e in o.events if not e.startswith("DRAW")]  # the blast's redraws
        return dict(changes(o, case, before), events=";".join(events) or "-", polluted=o.r(LIVE[3], "<h"),
                    intensity=o.r(INTENSITY), rand=o.r(RAND_STATE, "<I"),
                    sizes=[o.r(CITIES + 92 * (1 + i) + 0x0B, "<B") for i in range(len(case["cities"]))],
                    buildings=int.from_bytes(o.get(CITIES + 92 + 0x36, 5), "little"))
    if kind == "tally":
        before = put_map(o, case, rng)
        put_city(o, 1, *case["cities"][0])
        o.w(0x607666, 0, "<h")  # no units
        o.w(0x60765B, case["humans"], "<B")
        o.w(0x5D75A8, case["processing"])
        o.w(LIVE[2], case["tally"], "<h")
        o.call(TALLY, 1)
        assert set(changes(o, case, before).values()) == {"-"}
        return {"tally": o.r(LIVE[2], "<h")}
    if kind == "update":
        o.replace = {TERRAIN}
        o.w(LAST_MAP, len(case["maps"]) - 1, "<h")
        o.w(CURRENT_MAP, case["current"])
        put_counters(o, case, case["maps"])
        o.w(0x60765B, case["humans"], "<B")
        o.w(0x6031B8, case["quiet"], "<h")
        for i, (where, alive, solar) in enumerate(case["plants"]):
            put_city(o, i, 0, 0, 1 + i % 7, 3, solar << 29, 0, where, alive)
        o.w(0x607668, len(case["plants"]), "<h")
        o.call(UPDATE)
        return {"events": ";".join(o.events) or "-", "live": live(o), "current": o.r(CURRENT_MAP),
                "maps": get_counters(o, len(case["maps"]))}
    before = put_map(o, case, rng)
    if kind == "warm":
        put_counters(o, case, [[0, 0, 0, 0]])
        o.w(0x60765B, case["humans"], "<B")
        o.w(0x607668, 0, "<h")
        o.call(UPDATE)
        return dict(changes(o, case, before), events=";".join(o.events) or "-", live=live(o))
    o.call(TERRAIN, case["severity"], 0)
    return dict(changes(o, case, before), events=";".join(o.events[1:]) or "-")


TOT = "ToT 1.1 (civ2.bak, unpatched)"
CLEANROOM = "OpenCiv2 Cleanroom b7b57c01760528cb86d5df0bd1068bd4d31333c6"


def text(key, value):
    if key in ("ter", "own") and isinstance(value, list):
        return "".join(f"{v:x}" for v in value)
    if key in ("imp", "vis", "known") and isinstance(value, list):
        return "".join(f"{v:02x}" for v in value)
    if isinstance(value, list):
        nested = value and isinstance(value[0], list)
        return (";".join(",".join(map(str, v)) for v in value) if nested else ",".join(map(str, value))) or "-"
    return str(value)


def encode(kind, case, out):
    fields = lambda d: " ".join(f"{k}={text(k, v)}" for k, v in d.items())
    return f"{kind} {fields(case)} -> {fields(out)}"


def impassable_blast(o):
    """The blast 0x570b62 over an impassable land tile: remembered, but no fallout there."""
    rng = random.Random(1)
    case = {"w": 10, "h": 10, "flat": 0, "ter": [2] * 50, "imp": [0] * 50, "vis": [0] * 50, "own": [15] * 50,
            "impassable": 1 << 5}
    middle, neighbour = place(case, 4, 4), place(case, 5, 5)
    case["ter"][neighbour] = 5
    o.reset()
    put_map(o, case, rng)
    o.call(BLAST, 4, 4)
    tile = lambda i: o.r(TILE_BASE + 6 * i + 1, "<B")
    return {"fallout_on_the_target": tile(middle) >> 7, "fallout_on_the_impassable_neighbour": tile(neighbour) >> 7,
            "tiles_counted": o.r(LIVE[3], "<h")}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    o, lines, shares = Original(binary), [], {}
    for kind, count in KINDS:
        rng = random.Random(f"W05 {kind}")
        for _ in range(count):
            case = CASES[kind](rng)
            out = run_case(o, kind, case, rng)
            lines.append(encode(kind, case, out))
            for tag in {e.split(":")[0] + ("" if ":" not in e or e.split(":")[0] not in KEYED else ":" + e.split(":")[1])
                        for e in str(out.get("events", "-")).split(";")} - {"-"}:
                shares[f"{kind} {tag}"] = shares.get(f"{kind} {tag}", 0) + 1
            for key in ("ter", "imp", "own", "known"):
                if out.get(key, "-") != "-":
                    shares[f"{kind} changed {key}"] = shares.get(f"{kind} changed {key}", 0) + 1
    body = ("# kind inputs -> outputs (tools/pollution_check.py). Maps are stored-order hex: ter and own one digit a\n"
            "# tile, imp, vis and known (civs 1..7 in turn) two; outputs list index:value of what changed. Counters are\n"
            "# pressure,events,tally,polluted. cities x,y,owner,size (the first is the one processed); plants map,alive,solar.\n"
            + "\n".join(lines) + "\n")
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "edition": TOT,
        "rule": "W05",
        "reference": f"{CLEANROOM}, docs/algorithms/W05-pollution-and-global-warming.md: an index, no address or text taken; "
                     "the routines were found from civ2.bak's own references to POLLUTION, CHERNOBYL, FEARWARMING, GLOBALWARMING",
        "command": "python3 tools/pollution_check.py --report docs/evidence/pollution.json --vectors docs/evidence/pollution-vectors.txt",
        "mutations": "docs/evidence/mutations/pollution.json",
        "routines": {"0x4c3919": "pollution intensity", "0x4ca17c": "city pollution and meltdown",
                     "0x570aba": "placement (inside city)", "0x570b62": "blast tile effects (inside city)",
                     "0x4c109f": "computer cities' tally", "0x46fa3e": "warming pressure",
                     "0x46f6a7": "warming terrain pass", "0x56e2c3": "map switch (inside update)"},
        "replacement_callees": dict({f"{a:#x}": f"{n[0]} (recorded, UI)" for a, n in NOTES.items()}, **{
            "0x467c89/0x577774": "redraw, window refresh (UI)", "0x56e76e..0x56e861": "picture loop of the map switch (UI)",
            "0x4c35a2": "shield waste, `shield` contexts only (runs after the intensity)",
            "0x46f6a7": "recorded only, `update` contexts only"}),
        "cases": dict(KINDS, total=len(lines)), "shares": dict(sorted(shares.items())),
        "impassable_blast": impassable_blast(o),
        "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(),
        "scope": "Synthetic single-player contexts (network mode 0); the order in which the turn calls these "
                 "routines is read from the disassembly, not run.",
        "not_reached": ["network messages (0x607652 >= 3)", "the terrain pass with a current map other than its own (its one caller never does it)",
                        "terrain numbers above 10", "a city off the current map in 0x4ca17c"],
        "uncertain": ["whether a phase step after the second totals pass repeats the tally",
                      "the save offsets of the counters: no save of the installation holds a non-zero one"],
    }
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "shares", "impassable_blast", "vectors_sha256")}, indent=1))


if __name__ == "__main__":
    main()
