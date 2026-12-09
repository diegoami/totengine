#!/usr/bin/env python3
"""Original Caravan arrival menu (#566): the routine 0x54bf25(unit, city) a Caravan
(unit type role 7) enters when its move ends on a city (call site 0x54cf62 in the move
routine 0x54c69b), executed from the unpatched civ2.bak under Unicorn.

The routine decides which "Caravan Options" menu a human sees ("Keep moving", "Establish
trade route", "Help build WONDER": Labels.txt lines 178-180) and what each choice does:

* choice 1 calls the route routine 0x4338a8(unit, city) and ends the move (returns 1);
* choice 2 (Help Wonder; offered when the city builds a wonder, production item <= -0x28)
  adds the unit type's cost x the shield row factor ([0x5f5ebc]) to the city's shield stock
  (word +0x1e), tells the player how many shields the wonder still needs, flags the unit's
  home city for a support refresh (+0x06 |= 0x20000), deletes the unit (0x56c652) and returns 1;
* choice 0 or a cancelled box returns 0 and the unit moves on.

Without a menu (a computer civ, another active player, or a foreign city) the routine's
own flag decides: it is cleared for a computer civ's caravan that is home in this city, for
a computer civ's caravan in an own city whose flag byte +0x07 has bit 2, and for a
Go To (orders 0x0c) whose destination is not this city; a set flag takes choice 1.

Original callees run unchanged: none (the routine is straight-line over the tables it
reads). Replaced callees (declared in the report): the dialog object (0x557b4b, 0x5590e8,
0x5585f7, 0x559254 records the item id, 0x409580 answers the case's pick or -1), text and
picture helpers (UI), the route routine 0x4338a8 and the unit deletion 0x56c652 (recorded),
the message box 0x41b190 (its key recorded) and the number substitution 0x41b080
(recorded). The vectors hold synthetic maps and numbers only.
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
BATTLE, ROW, IMPROVEMENTS, LABELS = 0x6031B8, 0x5F5EBC, 0x5F6680, 0x5D16B0
UNIT_SLOT, CITY_SLOT, HOME_SLOT = 5, 3, 2
CARAVAN_TYPE = 6
SENTINEL = 0x100000
MENU = 0x54BF25
NO_POP = 0
STUBS = {
    0x557B4B: 4, 0x42F8D0: 4, 0x5590E8: 12, 0x4094D0: 0, 0x4094F0: 0, 0x40CDF0: 0,
    0x409520: 0, 0x40CE90: 0, 0x42F770: 0, 0x5585F7: 20, 0x42095E: 0, 0x559254: 12,
    0x409580: 4, 0x4338A8: 0, 0x490851: 0, 0x45A4B0: 0, 0x40CEF0: 0, 0x41B080: 0,
    0x41B190: 0, 0x56C652: 0, 0x41F4B8: 0, 0x55822A: 0,
}
THISCALL = {0x557B4B, 0x42F8D0, 0x5590E8, 0x5585F7, 0x559254, 0x409580, 0x55822A}


class Original:
    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX
        self.sp, self.ip, self.ax = UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0, 0x1000)  # FS:[0] exception chain
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(0x100000, 0x10000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count = struct.unpack_from("<H", binary, pe + 6)[0]
        optional = struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            offset = pe + 24 + optional + 40 * i
            _, address, size, raw = struct.unpack_from("<IIII", binary, offset + 8)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        self.pristine = bytes(cpu.mem_read(0x400000, 0x400000))
        self.pick = -1
        self.items, self.calls, self.numbers = [], [], []
        for address, pop in STUBS.items():
            cpu.hook_add(UC_HOOK_CODE, self._stub(address, pop), begin=address, end=address)

    def _stub(self, address, pop):
        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<5i", cpu.mem_read(esp + 4, 20))
            result = 0
            if address == 0x557B4B:
                cpu.mem_write(cpu.reg_read(self.cx), bytes(0x600))
            elif address == 0x559254:
                self.items.append(args[1])
            elif address == 0x409580:
                result = self.pick if self.pick in self.items else -1
            elif address == 0x4338A8:
                self.calls.append(f"route:{args[0]}:{args[1]}")
            elif address == 0x56C652:
                self.calls.append(f"delete:{args[0]}:{args[1]}")
            elif address == 0x41B190:
                self.calls.append(f"box:{args[0]:#x}")
            elif address == 0x41B080:
                self.numbers.append((args[0], args[1]))
            elif address == 0x42095E:
                result = 0x700000 + args[0]
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    @property
    def cx(self):
        from unicorn.x86_const import UC_X86_REG_ECX
        return UC_X86_REG_ECX

    def reset(self):
        self.cpu.mem_write(0x400000, self.pristine)

    def w(self, address, value, fmt):
        self.cpu.mem_write(address, struct.pack(fmt, value))

    def r(self, address, fmt):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def call(self, routine, *args):
        self.items, self.calls, self.numbers = [], [], []
        frame = struct.pack("<I", SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(routine, SENTINEL, count=2_000_000)
        assert self.cpu.reg_read(self.ip) == SENTINEL, f"{routine:#x} did not return"
        return struct.unpack("<i", struct.pack("<I", self.cpu.reg_read(self.ax)))[0]


def random_case(rng):
    civ = rng.choice((1, 1, 2))
    city_owner = rng.choice((civ, civ, civ, 3 - civ))
    cost = rng.choice((0, 1, 3, 5, 10, 20, 50, 127))
    city = (rng.randrange(2, 18) * 2 // 2 * 2, rng.randrange(2, 18))
    if (city[0] + city[1]) % 2:
        city = (city[0] + 1, city[1])
    home = rng.choice((-1, HOME_SLOT, HOME_SLOT, CITY_SLOT))
    orders = rng.choice((0xFF, 0xFF, 0xFF, 0x0C, 0x0C, 0x03))
    goto = city if rng.random() < 0.6 else (city[0] + 2, city[1])
    return {
        "civ": civ, "city_owner": city_owner, "cost": cost, "home": home, "orders": orders,
        "goto": goto, "city": city,
        "flag7": rng.choice((0, 0, 2, 0xFF, 1)),
        "prod": rng.choice([-0x28 - rng.randrange(0, 0x10) for _ in range(3)]
                           + [-rng.randrange(1, 0x28) for _ in range(2)]
                           + [rng.randrange(0, 50), 0]),
        "stock": rng.choice((0, 5, 30, 200, 1000, 32000)),
        "human": rng.choice((0b0110, 0b0110, 0b0010, 0b0100, 0)),
        "active": rng.choice((civ, civ, civ, 3 - civ)),
        "net": rng.choice((0, 0, 1, 3)),
        "battle": 1 if rng.random() < 0.05 else 0,
        "row": rng.choice((10, 10, 10, 5, 20)),
        "costs": [rng.choice((2, 4, 10, 25, 40, 90, 120)) for _ in range(0x4B)],
        "pick": rng.choice((-1, 0, 1, 1, 2, 2, 2, 3)),
    }


def setup(o, case):
    o.reset()
    o.w(BATTLE, case["battle"], "<h")
    o.w(HUMAN_MASK, case["human"], "<B")
    o.w(ACTIVE_CIV, case["active"], "<i")
    o.w(NET_MODE, case["net"], "<B")
    o.w(ROW, case["row"], "<B")
    o.w(LABELS, 0x720000, "<I")
    for civ in range(8):
        o.w(0x5F46B0 + 4 * civ, 0x730000 + civ, "<I")
    for i, cost in enumerate(case["costs"]):
        o.w(IMPROVEMENTS + 8 * i + 4, cost, "<B")
    o.cpu.mem_write(TYPES + 40 * CARAVAN_TYPE, bytes(40))
    o.w(TYPES + 40 * CARAVAN_TYPE + 0x10, case["cost"], "<b")
    o.w(TYPES + 40 * CARAVAN_TYPE + 0x12, 7, "<b")
    o.cpu.mem_write(UNITS, bytes(40 * 8))
    unit = bytearray(40)
    struct.pack_into("<hh", unit, 0, 0, 0)
    unit[8], unit[9], unit[0x0F] = CARAVAN_TYPE, case["civ"], 0
    unit[0x11] = case["orders"]
    unit[0x12] = case["home"] & 0xFF
    struct.pack_into("<hh", unit, 0x14, *case["goto"])
    o.cpu.mem_write(UNITS + 40 * UNIT_SLOT, bytes(unit))
    o.cpu.mem_write(CITIES, bytes(92 * 8))
    home = bytearray(92)
    home[0x0A] = case["civ"]
    o.cpu.mem_write(CITIES + 92 * HOME_SLOT, bytes(home))
    rec = bytearray(92)
    struct.pack_into("<hh", rec, 0, *case["city"])
    rec[0x0A] = case["city_owner"]
    rec[0x07] = case["flag7"]
    struct.pack_into("<h", rec, 0x1E, case["stock"])
    rec[0x3B] = case["prod"] & 0xFF
    o.cpu.mem_write(CITIES + 92 * CITY_SLOT, bytes(rec))


def city_flags(o, slot):
    return o.r(CITIES + 92 * slot + 6, "<I")


def run_case(o, case):
    setup(o, case)
    o.pick = case["pick"]
    result = o.call(MENU, UNIT_SLOT, CITY_SLOT)
    home = case["home"]
    flags = city_flags(o, home) if home in (HOME_SLOT, CITY_SLOT) else 0
    return encode(case, result, o, flags)


def joined(values):
    return "+".join(map(str, values)) or "-"


FIELDS = ("civ", "city_owner", "cost", "home", "orders", "flag7", "prod", "stock", "human",
          "active", "net", "battle", "row", "pick")


def encode(case, result, o, flags):
    inputs = [str(case[f]) for f in FIELDS]
    goto = f"{case['goto'][0]},{case['goto'][1]}"
    city = f"{case['city'][0]},{case['city'][1]}"
    prod = case["prod"]
    item = -prod if prod <= 0 else 0
    cost = case["costs"][item] if item < len(case["costs"]) else 0
    stock = o.r(CITIES + 92 * CITY_SLOT + 0x1E, "<h")
    return " ".join([city, goto, *inputs, str(cost), "->", str(result), joined(o.items),
                     joined(o.calls), joined(f"{i}={v}" for i, v in o.numbers), str(stock),
                     f"{flags:#x}"])


HEADER = (
    "# city_xy goto_xy civ city_owner type_cost home_slot orders flag7 production_item stock "
    "human_mask active_civ net battle row pick improvement_cost(of -item) -> return menu_ids "
    "calls(route:unit:city, delete:unit:1, box:key) numbers(index=value) stock_after "
    "home_city_flags_after\n"
    "# unit slot 5, destination city slot 3, home city slot 2; Caravan role 7; "
    "menu ids 0 keep moving, 1 establish trade route, 2 help build wonder\n")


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
        "routines": {"caravan_menu": "0x54bf25", "call_site": "0x54cf62 (move routine 0x54c69b)"},
        "replacement_callees": {
            "0x557b4b/0x5590e8/0x5585f7/0x559254/0x409580/0x55822a": "menu dialog object (items "
                "recorded; run answers the case's pick or -1)",
            "0x4338a8": "establish trade route (recorded)",
            "0x56c652": "delete unit (recorded)",
            "0x41b190": "message box (key recorded)",
            "0x41b080": "number substitution (recorded)",
            "text/picture/sound helpers": "UI"},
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
