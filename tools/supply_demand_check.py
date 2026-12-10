#!/usr/bin/env python3
"""Original supply/demand refresh (#566, task #22): the city routine 0x430232(city),
executed from the unpatched civ2.bak under Unicorn.

The routine decides which three commodities a city supplies (record bytes +0x3d..+0x3f)
and which three it demands (+0x40..+0x42). It runs when the city's flag 0x20000 is set,
the debug byte 0x607657 is set or (turn + city slot) & 15 == 0, and clears 0x20000. It
counts the terrain of the 21 squares of the city radius (glacier counted as tundra),
rivers (tile byte +0 bit 0x80), special resources (+3 to the terrain's count) and roads
(tile byte +1 bit 0x10), then fills two sixteen-entry score arrays: demand scores at
0x5e6e50 and supply scores at 0x5e6f78. The formulas also read the city's size and
position, the civ's advance count (civ byte +0x10), its leader id (civ word +6: 9, 10,
11 and 17 change scores), the city tile's landmass number and that landmass's tile count
(table 0x61bca8, stride 40), the known-by-anyone byte of advance 14 (0x6076e0), 23
advance tests, 15 improvement tests and one wonder test. Of each commodity pair only the
larger score survives (the smaller, when positive, becomes 0); both arrays are bubble
sorted (0x411d62, stable) and the top three non-negative entries become supply and
demand. A position hash then may replace the second demand and the second supply
(commodities 14 and 15 need advances 0x25 and 0x3a). Last, supplies already carried on
a route or by a caravan homed in the city (role 7, its commodity byte +0x0f) and the
demand the partner city's route back carries are negated.

Native quirk: the road counter is the stack slot ebp-0x130, which the routine never
initialises. The probe writes a known value there (the case's "stale" number); the
engine starts the count at 0 (engine policy, declared in the evidence).

Original callees run unchanged: the tile readers 0x56fff0, 0x5700ff, 0x5701d1,
0x570f15, the special-resource test 0x5707a6, the bounds test 0x4030f0, the x wrap
0x566ae2, the clamp 0x566a30, the shift 0x566e7c, the sort 0x411d62, the advance test
0x49c820 and the improvement test 0x43002e. Replaced callee (declared in the report):
the civ-has-wonder test 0x444a61(civ, 10), which answers the case's flag. The vectors
hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

UNITS, TYPES, CITIES = 0x607C58, 0x5F4700, 0x5FD150
UNIT_COUNT, CITY_COUNT = 0x607666, 0x607668
TURN, GAME_FLAGS, DEBUG, KNOWN14 = 0x607648, 0x607638, 0x607657, 0x6076E0
CIVS, CIV_STRIDE = 0x5F68A8, 3348
MAP_W, MAP_H, MAP_AREA, CUR_MAP, TILES, SEED = (
    0x6705A0, 0x6705A2, 0x6705A4, 0x6762F8, 0x5DEAA8, 0x6705A8)
LANDMASSES = 0x61BCA8
DEMAND, SUPPLY = 0x5E6E50, 0x5E6F78
TILE_BASE = 0x200000
W, H = 32, 30  # doubled width, height
SENTINEL = 0x100000
REFRESH = 0x430232
RECORD = 0x431B30  # every formula done, before the pairwise cancel
WONDER = 0x444A61
STACK_TOP = 0x10F000
STALE_SLOT = STACK_TOP - 4 - 0x130
TECHS = (0x05, 0x0A, 0x10, 0x16, 0x17, 0x25, 0x27, 0x30, 0x3A, 0x41, 0x46)
BUILDINGS = (0x05, 0x09, 0x0A, 0x0B, 0x0D, 0x0F, 0x11, 0x12, 0x13, 0x14, 0x15, 0x19,
             0x1D)
TRADE_TYPES = (0x30, 0x31)  # role 7 in the probe's type table
OTHER_TYPES = (0x02, 0x1F)
LANDMASS_SIZES = (3, 24, 25, 26, 120, 300, 301, 400, 401, 900)
# The city radius (0x5d1620 dx / 0x5d1650 dy), the centre last.
RADIUS = list(zip((1, 2, 1, 0, -1, -2, -1, 0, 2, 2, -2, -2, 1, 3, 3, 1, -1, -3, -3, -1, 0),
                  (-1, 0, 1, 2, 1, 0, -1, -2, -2, 2, 2, -2, -3, -1, 1, 3, 3, 1, -1, -3, 0)))


class Original:
    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX
        self.sp, self.ip, self.ax = UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0, 0x1000)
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
        self.pristine = bytes(cpu.mem_read(0x400000, 0x400000))
        self.case = None
        self.scores = None
        cpu.hook_add(UC_HOOK_CODE, self._wonder, begin=WONDER, end=WONDER)
        cpu.hook_add(UC_HOOK_CODE, self._record, begin=RECORD, end=RECORD)

    def _wonder(self, cpu, _address, _size, _):
        esp = cpu.reg_read(self.sp)
        civ, wonder = struct.unpack("<ii", cpu.mem_read(esp + 4, 8))
        assert wonder == 10
        cpu.reg_write(self.ax, int(self.case["hoover"] and civ == self.case["owner"]))
        cpu.reg_write(self.sp, esp + 4)
        cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])

    def _record(self, cpu, _address, _size, _):
        self.scores = (list(struct.unpack("<16i", cpu.mem_read(DEMAND, 64))),
                       list(struct.unpack("<16i", cpu.mem_read(SUPPLY, 64))))

    def reset(self):
        self.cpu.mem_write(0x400000, self.pristine)
        self.cpu.mem_write(0x100000, bytes(0x10000))

    def w(self, address, value, fmt):
        self.cpu.mem_write(address, struct.pack(fmt, value))

    def r(self, address, fmt):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def call(self, routine, *args):
        self.scores = None
        frame = struct.pack("<I", SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(STACK_TOP, frame)
        self.cpu.reg_write(self.sp, STACK_TOP)
        self.cpu.emu_start(routine, SENTINEL, count=3_000_000)
        assert self.cpu.reg_read(self.ip) == SENTINEL, f"{routine:#x} did not return"


def stored(x, y):
    return (W // 2) * y + (x // 2)


def random_tile(rng):
    terrain = rng.choice((0, 1, 1, 2, 2, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10, 10))
    byte0 = terrain | (0x40 if rng.random() < 0.25 else 0) | (0x80 if rng.random() < 0.2 else 0)
    byte1 = rng.choice((0, 0, 0x10, 0x14, 0x30, 0x04, 0x08))
    return byte0, byte1


def random_case(rng):
    slot = rng.randrange(1, 12)
    x = rng.choice((0, 1, 2, 3, W - 2, W - 1)) if rng.random() < 0.25 else rng.randrange(W)
    y = rng.choice((0, 1, 2, H - 2, H - 1)) if rng.random() < 0.2 else rng.randrange(H)
    if (x + y) % 2:
        x = (x + 1) % W
    gate = rng.random()
    flags = rng.choice((0, 0x2, 0x400, 0x41))
    if gate < 0.6:
        flags |= 0x20000
    tiles = [random_tile(rng) for _ in range((W // 2) * H)]
    landmass = rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 16, 17, 18, 20, 25, 30, 33))
    sizes = {n: rng.choice(LANDMASS_SIZES) for n in range(64)}
    others = rng.sample([s for s in range(12) if s != slot], 4)
    routes = []
    for k in range(rng.choice((0, 0, 1, 2, 3, 3))):
        routes.append({"partner": others[k], "commodity": rng.randrange(-1, 16),
                       "back": rng.choice((-1, rng.randrange(16), rng.randrange(16)))})
    units = []
    for _ in range(rng.choice((0, 0, 1, 2, 4))):
        units.append({"alive": rng.random() < 0.9,
                      "home": rng.choice((slot, slot, slot, others[0])),
                      "type": rng.choice(TRADE_TYPES + OTHER_TYPES),
                      "commodity": rng.randrange(-2, 16)})
    return {
        "slot": slot, "x": x, "y": y, "size": rng.choice(
            (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 15, 18, 20, 21, 25, 30, 40)),
        "owner": rng.choice((0, 1, 2, 3, 4, 5, 6, 7)),
        "flags": flags, "turn": rng.randrange(0, 600),
        "debug": 1 if gate > 0.95 else 0,
        "flat": rng.random() < 0.3,
        "seed": rng.randrange(1 << 16),
        "tiles": tiles, "landmass": landmass, "sizes": sizes,
        "advances": rng.choice((0, 3, 7, 8, 9, 12, 15, 16, 19, 20, 23, 24, 30, 31, 32, 33,
                                40, 47, 48, 49, 60, 75, 89)),
        "leader": rng.choice((0, 1, 5, 8, 9, 10, 11, 12, 16, 17, 18, 20)),
        "techs": {t: rng.random() < 0.45 for t in TECHS},
        "buildings": {b: rng.random() < 0.3 for b in BUILDINGS},
        "hoover": rng.random() < 0.2,
        "known14": rng.choice((0, 0, 1, 0x80, 0x22)),
        "routes": routes, "units": units,
        "supply": [rng.randrange(-16, 16) for _ in range(3)],
        "demand": [rng.randrange(-16, 16) for _ in range(3)],
        "stale": rng.choice((0, 0, 0, 1, 5, -3)),
    }


def setup(o, case):
    o.reset()
    o.case = case
    o.w(GAME_FLAGS, 0x8000 if case["flat"] else 0, "<H")
    o.w(MAP_W, W, "<h")
    o.w(MAP_H, H, "<h")
    o.w(MAP_AREA, (W // 2) * H, "<h")
    o.w(CUR_MAP, 0, "<i")
    o.w(TILES, TILE_BASE, "<I")
    o.w(SEED, case["seed"], "<H")
    o.w(TURN, case["turn"], "<h")
    o.w(DEBUG, case["debug"], "<B")
    o.w(KNOWN14, case["known14"], "<B")
    tiles = bytearray((W // 2) * H * 6)
    for i, (b0, b1) in enumerate(case["tiles"]):
        tiles[6 * i], tiles[6 * i + 1] = b0, b1
    tiles[stored(case["x"], case["y"]) * 6 + 3] = case["landmass"]
    o.cpu.mem_write(TILE_BASE, bytes(tiles))
    table = bytearray(256 * 40)
    for n, size in case["sizes"].items():
        struct.pack_into("<h", table, 40 * n, size)
    o.cpu.mem_write(LANDMASSES, bytes(table))
    o.cpu.mem_write(CIVS - 0x20, bytes(CIV_STRIDE * 8 + 0x40))
    base = CIVS + CIV_STRIDE * case["owner"]
    o.w(base + 0x10, case["advances"], "<B")
    o.w(base + 6, case["leader"], "<h")
    bitmap = bytearray(13)
    for tech, on in case["techs"].items():
        if on:
            bitmap[tech >> 3] |= 1 << (tech & 7)
    o.cpu.mem_write(0x5F6900 + CIV_STRIDE * case["owner"], bytes(bitmap))
    for t in TRADE_TYPES + OTHER_TYPES:
        o.w(TYPES + 40 * t + 0x12, 7 if t in TRADE_TYPES else 1, "<B")
    o.cpu.mem_write(CITIES, bytes(92 * 12))
    o.w(CITY_COUNT, 12, "<h")
    rec = bytearray(92)
    struct.pack_into("<hhhI", rec, 0, case["x"], case["y"], 0, case["flags"])
    rec[0x0A], rec[0x0B] = case["owner"], case["size"]
    rec[0x3C] = len(case["routes"])
    for k in range(3):
        rec[0x3D + k] = case["supply"][k] & 0xFF
        rec[0x40 + k] = case["demand"][k] & 0xFF
        rec[0x43 + k] = 0xFF
        struct.pack_into("<h", rec, 0x46 + 2 * k, -1)
    for k, route in enumerate(case["routes"]):
        rec[0x43 + k] = route["commodity"] & 0xFF
        struct.pack_into("<h", rec, 0x46 + 2 * k, route["partner"])
    for b, on in case["buildings"].items():
        if on:
            rec[0x36 + (b >> 3)] |= 1 << (b & 7)
    struct.pack_into("<I", rec, 0x56, 900 + case["slot"])
    o.cpu.mem_write(CITIES + 92 * case["slot"], bytes(rec))
    # Partners: a route back to this city (its commodity "back", -1 = none) in slot k.
    for k, route in enumerate(case["routes"]):
        p = bytearray(92)
        if route["back"] >= -1:
            p[0x3C] = k + 1
            for j in range(3):
                p[0x43 + j] = 0xFF
                struct.pack_into("<h", p, 0x46 + 2 * j, -1)
            p[0x43 + k] = route["back"] & 0xFF
            struct.pack_into("<h", p, 0x46 + 2 * k, case["slot"])
        o.cpu.mem_write(CITIES + 92 * route["partner"], bytes(p))
    o.cpu.mem_write(UNITS, bytes(40 * 8))
    o.w(UNIT_COUNT, len(case["units"]), "<h")
    for i, unit in enumerate(case["units"]):
        u = bytearray(40)
        u[8], u[0x0F], u[0x12] = unit["type"], unit["commodity"] & 0xFF, unit["home"]
        struct.pack_into("<I", u, 0x1E, 700 + i if unit["alive"] else 0)
        o.cpu.mem_write(UNITS + 40 * i, bytes(u))
    o.w(STALE_SLOT, case["stale"], "<i")


def run_case(o, case):
    setup(o, case)
    o.call(REFRESH, case["slot"])
    base = CITIES + 92 * case["slot"]
    supply = [o.r(base + 0x3D + k, "<b") for k in range(3)]
    demand = [o.r(base + 0x40 + k, "<b") for k in range(3)]
    return encode(case, o.scores, supply, demand, o.r(base + 6, "<I"))


def joined(values):
    return "+".join(map(str, values)) or "-"


def radius_tiles(case):
    """The 21 squares the routine reads, in radius order: tile bytes +0 and +1 as hex,
    '----' off the map (after the x wrap, which a flat world skips)."""
    out = []
    for dx, dy in RADIUS:
        x, y = case["x"] + dx, case["y"] + dy
        if not case["flat"]:
            x = x + W if x < 0 else x - W if x >= W else x
        if 0 <= x < W and 0 <= y < H:
            b0, b1 = case["tiles"][stored(x, y)]
            out.append(f"{b0:02x}{b1:02x}")
        else:
            out.append("----")
    return "".join(out)


def encode(case, scores, supply, demand, flags):
    tiles = radius_tiles(case)
    sizes = case["sizes"].get(case["landmass"], 0)
    techs = "".join("1" if case["techs"][t] else "0" for t in TECHS)
    buildings = "".join("1" if case["buildings"][b] else "0" for b in BUILDINGS)
    routes = joined(f"{r['partner']}:{r['commodity']}:{r['back']}" for r in case["routes"])
    units = joined(f"{int(u['alive'])}:{u['home']}:{u['type']}:{u['commodity']}"
                   for u in case["units"])
    inputs = [case["slot"], case["x"], case["y"], case["size"], case["owner"],
              f"{case['flags']:#x}", case["turn"], case["debug"], int(case["flat"]),
              case["seed"], case["landmass"], case["advances"], case["leader"], techs,
              buildings, int(case["hoover"]), case["known14"], case["stale"],
              joined(case["supply"]), joined(case["demand"]), routes, units, sizes, tiles]
    raw = "- -" if scores is None else f"{joined(scores[0])} {joined(scores[1])}"
    return " ".join(map(str, [*inputs, "->", raw, joined(supply), joined(demand),
                              f"{flags:#x}"]))


HEADER = (
    "# slot x y size owner flags turn debug607657 flat seed6705a8 landmass advances "
    f"leader techs({','.join(hex(t) for t in TECHS)}) "
    f"buildings({','.join(hex(b) for b in BUILDINGS)}) hoover(0x444a61 civ,10) "
    "known14(0x6076e0) stale(ebp-0x130) supply_before demand_before "
    "routes(partner:commodity:back) units(alive:home:type:commodity; types 0x30,0x31 "
    "role 7) landmass_size(table 0x61bca8 word +0 of the city's landmass) "
    "radius_tiles(byte0 byte1 hex per square in 0x5d1620 order, ---- off the map) -> "
    "demand_scores(0x5e6e50) supply_scores(0x5e6f78) (both before the pairwise "
    "cancel, '-' when the gate skipped) supply_after demand_after flags_after\n"
    f"# map {W}x{H} (doubled width), map 0; the city tile's byte +3 is the landmass\n")


def run(binary, count, seed=22):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng)) for _ in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=1500)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    ran = sum(1 for line in lines if "-> - -" not in line)
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": {"supply_demand_refresh": "0x430232", "sort": "0x411d62"},
        "replacement_callees": {
            "0x444a61": "civ-has-wonder test, wonder 10 (answers the case's flag)"},
        "native_quirk": "the road counter ebp-0x130 is never initialised; the probe "
                        "writes the case's stale value there",
        "cases": len(lines),
        "refreshed": ran,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "refreshed", "vectors_sha256")}))


if __name__ == "__main__":
    main()
