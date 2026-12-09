#!/usr/bin/env python3
"""Original Establish trade route (#566): the caravan's arrival routine
0x4338a8(unit, city), executed from the unpatched civ2.bak under Unicorn.

The routine computes the one-time delivery bonus ("Revenue: N gold", @CARAVAN) from the
distance between the caravan's home city and the destination, both cities' cached trade,
the commodity, demand matches, techs and a random roll, pays it into the treasury and
the research box (or, for a food caravan, feeds the city), changes the two civs'
attitudes, uses the unit up, and puts the route in both cities' route slots through
0x433585 (an existing route is kept, a free slot is filled, otherwise the weakest route
is replaced when the partner's trade is not below its value), once for the cargo
commodity and once for the best of the destination's three supplies.

Original callees run unchanged: 0x433585 and its slot setter 0x433518, the clamp 0x566a30,
the CRT rand 0x5b11d0 (seed word 0x5e2590), the distance 0x566dad, the tile reader
0x5701d1 (landmass byte +3) and the tech test 0x49c820. Replaced callees (declared in the
report): the connection factor 0x471a13 and the research cost 0x4a1ae0 (both answer the
case's number; each is verified by its own probe), the improvement test 0x43002e (the
case's Airports and Superhighways), the supply/demand refresh 0x430232, the city refresh
0x4c5268, the attitude changer 0x447160 and the unit deletion 0x56c652 (all recorded) and
the UI/network helpers (message boxes, sounds, pictures, text numbers: the revenue number
0x41b080 is recorded). The vectors hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
from pathlib import Path

UNITS, TYPES, CITIES = 0x607C58, 0x5F4700, 0x5FD150
HUMAN_MASK, ACTIVE_CIV, NET_MODE = 0x60765B, 0x67A6E0, 0x607652
FLAGS, TURN, GAME_FLAGS = 0x607640, 0x607648, 0x607638
CIVS, CIV_STRIDE = 0x5F68A8, 3348
RAND_SEED, FEAST = 0x5E2590, 0x6537E0
MAP_W, MAP_H, MAP_AREA, CUR_MAP, TILES = 0x6705A0, 0x6705A2, 0x6705A4, 0x6762F8, 0x5DEAA8
TILE_BASE, HEAP = 0x200000, 0x300000
W = H = 20
SENTINEL = 0x100000
UNIT_SLOT, HOME_SLOT, DEST_SLOT = 5, 2, 3
CARAVAN_TYPE, FREIGHT = 6, 0x31
ROUTE = 0x4338A8
STUBS = {
    0x471A13: 0, 0x4A1AE0: 0, 0x43002E: 0, 0x430232: 0, 0x4C5268: 0, 0x447160: 0,
    0x56C652: 0, 0x41F4B8: 0, 0x40CEF0: 0, 0x41B080: 0, 0x45A4B0: 0, 0x436000: 0,
    0x435FD0: 0, 0x4F0910: 0, 0x40CFC0: 0, 0x532E2A: 0, 0x45711A: 0,
}
TECHS = (0x26, 0x39, 0x43, 0x1E)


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
        self.case = None
        self.events = []
        for address, pop in STUBS.items():
            cpu.hook_add(UC_HOOK_CODE, self._stub(address, pop), begin=address, end=address)

    def _stub(self, address, pop):
        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<6i", cpu.mem_read(esp + 4, 24))
            result = 0
            if address == 0x471A13:
                result = self.case["connection"]
            elif address == 0x4A1AE0:
                result = self.case["research_cost"]
            elif address == 0x43002E:
                result = int(args[1] in self.case["buildings"].get(args[0], ()))
            elif address == 0x430232:
                self.events.append(f"refresh:{args[0]}")
            elif address == 0x4C5268:
                self.events.append(f"city:{args[0]}")
            elif address == 0x447160:
                self.events.append(f"attitude:{args[0]}:{args[1]}:{args[2]}")
            elif address == 0x56C652:
                self.events.append(f"delete:{args[0]}")
            elif address == 0x41B080:
                self.events.append(f"revenue:{args[0]}={args[1]}")
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def reset(self):
        self.cpu.mem_write(0x400000, self.pristine)

    def w(self, address, value, fmt):
        self.cpu.mem_write(address, struct.pack(fmt, value))

    def r(self, address, fmt):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def call(self, routine, *args):
        self.events = []
        frame = struct.pack("<I", SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(routine, SENTINEL, count=3_000_000)
        assert self.cpu.reg_read(self.ip) == SENTINEL, f"{routine:#x} did not return"
        return struct.unpack("<i", struct.pack("<I", self.cpu.reg_read(self.ax)))[0]


def stored(x, y):
    return (W // 2) * y + (x // 2)


def tile_at(rng):
    x, y = rng.randrange(W), rng.randrange(H)
    if (x + y) % 2:
        x = (x + 1) % W
    return x, y


def random_city(rng, taken):
    while True:
        at = tile_at(rng)
        if at not in taken:
            return at


def random_case(rng):
    civ = rng.choice((1, 1, 2))
    taken = set()
    home_at = random_city(rng, taken)
    taken.add(home_at)
    dest_at = random_city(rng, taken)
    other = []
    for _ in range(5):
        at = random_city(rng, taken | {dest_at} | set(other))
        other.append(at)
    owners = {HOME_SLOT: civ, DEST_SLOT: rng.choice((civ, 3 - civ, 3 - civ))}
    # Every city sits on its own tile; cities 0, 1, 4, 5 and 6 are the other civs' or the unit's.

    def route_state():
        count = rng.choice((0, 0, 1, 2, 3, 3))
        slots = [{"partner": rng.choice((0, 1, 4, 5, 6, HOME_SLOT, DEST_SLOT)),
                  "commodity": rng.choice((-1, 0, 2, 5, 9, 15))} for _ in range(3)]
        return {"count": count, "slots": slots,
                "supply": [rng.choice((-12, -5, -1, 0, 3, 7, 9, 12, 14)) for _ in range(3)],
                "demand": [rng.choice((-1, 3, 5, 8, 9, 12, 14, 15)) for _ in range(3)],
                "trade": rng.choice((0, 3, 12, 25, 40, 90)),
                "size": rng.randrange(1, 25),
                "airport": rng.random() < 0.3, "highways": rng.random() < 0.3}

    cities = {HOME_SLOT: route_state(), DEST_SLOT: route_state()}
    for slot in (0, 1, 4, 5, 6):
        cities[slot] = {**route_state(), "count": 0 if slot > 3 else rng.choice((0, 1))}
        owners[slot] = rng.choice((1, 2, 3))
    positions = {HOME_SLOT: home_at, DEST_SLOT: dest_at, 0: other[0], 1: other[1],
                 4: other[2], 5: other[3], 6: other[4]}
    trades = [rng.choice((0, 4, 14, 33, 60)) for _ in range(8)]
    for slot, trade in zip(range(8), trades):
        if slot in cities:
            cities[slot]["trade"] = trade
    landmass = {at: rng.choice((1, 2, 3)) for at in [home_at, dest_at]}
    if rng.random() < 0.4:
        landmass[dest_at] = landmass[home_at]
    return {
        "civ": civ, "owners": owners, "positions": positions, "cities": cities,
        "landmass": landmass,
        "type": rng.choice((CARAVAN_TYPE, CARAVAN_TYPE, FREIGHT)),
        "commodity": rng.choice((-1, -1, 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16)),
        "has_home": rng.random() < 0.9, "flags": rng.choice((0, 0, 4, 8, 12)),
        "turn": rng.choice((10, 90, 150, 199, 200, 260, 400)),
        "techs": {t: rng.random() < 0.4 for t in TECHS},
        "connection": rng.choice((0, 1, 2)),
        "research_cost": rng.choice((7, 40, 90, 150, 400, 900, 3000, 20000)),
        "seed": rng.randrange(1 << 31),
        "treasury": rng.choice((0, 50, 1000)), "bulbs": rng.choice((0, 33, 500)),
        "feast": rng.choice((10, 20)),
        "human": rng.choice((0, 0b0110)),
        "active": rng.choice((1, 2)),
    }


def setup(o, case):
    o.reset()
    o.case = dict(case, buildings={
        slot: {32 for _ in [0] if c["airport"]} | {25 for _ in [0] if c["highways"]}
        for slot, c in case["cities"].items()})
    o.w(0x5F5EB8, 3, "<B")
    o.w(GAME_FLAGS, 0, "<H")
    o.w(MAP_W, W, "<h")
    o.w(MAP_H, H, "<h")
    o.w(MAP_AREA, (W // 2) * H, "<h")
    o.w(CUR_MAP, 0, "<i")
    o.w(TILES, TILE_BASE, "<I")
    o.w(TURN, case["turn"], "<h")
    o.w(FLAGS, case["flags"], "<H")
    o.w(HUMAN_MASK, case["human"], "<B")
    o.w(ACTIVE_CIV, case["active"], "<i")
    o.w(NET_MODE, 0, "<B")
    o.w(FEAST, case["feast"], "<i")
    o.w(RAND_SEED, case["seed"], "<I")
    for civ in range(8):
        o.w(0x5DEAD0 + 4 * civ, HEAP + 0x400 * civ, "<I")
    o.cpu.mem_write(CIVS - 0x20, bytes(CIV_STRIDE * 8 + 0x40))
    for civ in (1, 2, 3):
        base = CIVS + CIV_STRIDE * civ
        o.w(base + 2, case["treasury"], "<i")
        o.w(base + 8, case["bulbs"], "<h")
    tiles = bytearray((W // 2) * H * 6)
    for at, number in case["landmass"].items():
        tiles[stored(*at) * 6 + 3] = number
    o.cpu.mem_write(TILE_BASE, bytes(tiles))
    # The civ tech bitmaps (0x49c820): bit t of the civ's table at 0x5f6900.
    for civ in (1, 2, 3):
        table = bytearray(0x18)
        if civ == case["civ"]:
            for tech, on in case["techs"].items():
                if on:
                    table[tech >> 3] |= 1 << (tech & 7)
        o.cpu.mem_write(0x5F6900 + CIV_STRIDE * civ, bytes(table))
    o.cpu.mem_write(UNITS, bytes(40 * 8))
    unit = bytearray(40)
    struct.pack_into("<hh", unit, 0, *case["positions"][HOME_SLOT])
    unit[8], unit[9], unit[0x0F] = case["type"], case["civ"], case["commodity"] & 0xFF
    unit[0x12] = HOME_SLOT if case["has_home"] else 0xFF
    o.cpu.mem_write(UNITS + 40 * UNIT_SLOT, bytes(unit))
    o.cpu.mem_write(CITIES, bytes(92 * 8))
    o.w(0x607668, 8, "<h")  # city slots in use
    for slot, city in case["cities"].items():
        rec = bytearray(92)
        struct.pack_into("<hh", rec, 0, *case["positions"][slot])
        rec[0x0A] = case["owners"].get(slot, 3)
        struct.pack_into("<I", rec, 0x56, 900 + slot)  # a live city: its name word
        rec[0x0B] = city["size"]
        struct.pack_into("<h", rec, 0x20, city["trade"])
        rec[0x3C] = city["count"]
        for k in range(3):
            rec[0x3D + k] = city["supply"][k] & 0xFF
            rec[0x40 + k] = city["demand"][k] & 0xFF
            rec[0x43 + k] = city["slots"][k]["commodity"] & 0xFF
            struct.pack_into("<h", rec, 0x46 + 2 * k, city["slots"][k]["partner"])
        o.cpu.mem_write(CITIES + 92 * slot, bytes(rec))


def city_after(o, slot):
    base = CITIES + 92 * slot
    count = o.r(base + 0x3C, "<b")
    commodities = [o.r(base + 0x43 + k, "<b") for k in range(3)]
    partners = [o.r(base + 0x46 + 2 * k, "<h") for k in range(3)]
    return (count, commodities, partners, o.r(base + 6, "<I"), o.r(base + 0x1C, "<h"))


def run_case(o, case):
    setup(o, case)
    o.call(ROUTE, UNIT_SLOT, DEST_SLOT)
    civ_base = CIVS + CIV_STRIDE * case["civ"]
    return encode(case, o, o.r(civ_base + 2, "<i"), o.r(civ_base + 8, "<h"))


def joined(values):
    return "+".join(map(str, values)) or "-"


def city_text(slot, city, case):
    x, y = case["positions"][slot]
    own = case["owners"][slot]
    slots = ",".join(f"{s['partner']}:{s['commodity']}" for s in city["slots"])
    flags = ("a" if city["airport"] else "") + ("h" if city["highways"] else "") or "-"
    return (f"{x},{y},{own},{city['size']},{city['trade']},{city['count']},{slots},"
            f"{joined(city['supply'])},{joined(city['demand'])},{flags}")


def after_text(after):
    count, commodities, partners, flags, food = after
    return f"{count},{joined(commodities)},{joined(partners)},{flags:#x},{food}"


def encode(case, o, treasury, bulbs):
    techs = "".join("1" if case["techs"][t] else "0" for t in TECHS)
    land = ",".join(f"{case['landmass'][case['positions'][s]]}" for s in (HOME_SLOT, DEST_SLOT))
    inputs = [case["human"], case["civ"], case["type"], case["commodity"], int(case["has_home"]), case["flags"],
              case["turn"], techs, case["connection"], case["research_cost"], case["seed"],
              case["treasury"], case["bulbs"], case["feast"], land]
    cities = " ".join(city_text(s, case["cities"][s], case) for s in sorted(case["cities"]))
    after = " ".join(after_text(city_after(o, s)) for s in (HOME_SLOT, DEST_SLOT))
    return " ".join(map(str, [*inputs, cities, "->", joined(o.events), treasury, bulbs,
                              after, f"{o.r(RAND_SEED, '<I')}"]))


HEADER = (
    "# human_mask civ unit_type commodity has_home flags607640 turn techs(0x26,0x39,0x43,0x1e) "
    "connection(0x471a13) research_cost(0x4a1ae0) rand_seed treasury bulbs feast "
    "landmass(home,dest) cities 0..6 (city = x,y,owner,size,trade,route_count,"
    "partner:commodity x3,supply,demand,a=Airport/h=Superhighways) -> events(revenue:0=N, "
    "attitude:civ:civ:delta, delete:unit, refresh:city, city:city) treasury_after bulbs_after "
    "home_after dest_after (count,commodities,partners,flags,food_box) rand_seed_after\n"
    "# unit slot 5, home city slot 2, destination city slot 3; partners 0,1,4,5,6 are other "
    "cities (4..6 with trade values), the unit's civ is 1 or 2\n")


def run(binary, count, seed=566):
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
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": {"establish_route": "0x4338a8", "add_route": "0x433585",
                     "set_slot": "0x433518"},
        "replacement_callees": {
            "0x471a13": "connection factor (answers the case's number)",
            "0x4a1ae0": "research cost (answers the case's number)",
            "0x43002e": "city improvement test (the case's Airports and Superhighways)",
            "0x430232/0x4c5268/0x447160/0x56c652": "refreshes, attitude change, unit "
                "deletion (recorded)",
            "0x41b080": "text number (the revenue is recorded)",
            "UI/network helpers": "message boxes, sounds, pictures"},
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
