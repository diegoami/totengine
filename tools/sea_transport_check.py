#!/usr/bin/env python3
"""Original sea transport: boarding, carrying and unloading (#563).

Executes the unpatched civ2.bak unit move 0x54c69b(unit, direction, 3) under
Unicorn on synthetic contexts. Every native caller passes flags 3: the
keypad keys (0x40e946, 0x4108e3), the Go To step (0x4a33e9) and the stack
move (0x40e39f). Each context is one human civilization's units on a 20x20
wrapping map whose land lies within 4 tiles of the moving unit, with no
foreign units, so no combat:

* board  - a land unit steps from land onto an ocean tile;
* carry  - a ship steps from ocean to ocean with land units on its tile;
* depart - a ship steps out of its own city onto ocean;
* arrive - a ship steps from ocean into its own city;
* unload - a land unit steps from an ocean tile onto land;
* beach  - a ship steps onto land without a city;
* walk   - a land unit steps from land to land (control).

Units are placed with the original placement routine 0x569856, in the
case's order, so the tile stacks (record +0x1a/+0x1c) are the original's.
Original callees execute unchanged, including the stack walkers 0x56909a/
0x568fdf, the capacity counter 0x56b64b, the stack checker 0x568860, the
ship move 0x5373eb and the stack move 0x569f41. Replaced callees (declared
in the report): the CRT rand 0x5b11d0 (returns the case's value, draws
counted), the message box 0x40cf90 (key recorded, returns 0) and UI,
animation, network and debug-log helpers that write no game state.

The terrain move costs (table 0x5d11f0, filled by the Rules.txt loader at
start-up) are written from the Original rules' @TERRAIN move column.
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
TERRAIN = 0x5D11F0
MOVE, PLACE, RAND, POPUP, CHOOSE = 0x54C69B, 0x569856, 0x5B11D0, 0x40CF90, 0x436000
TILE_BASE = 0x200000
HEAP = 0x300000
W = H = 20
SENTINEL = 0x100000
OWNER = 1
OCEAN = 10
SLOTS = 16
DX = [1, 2, 1, 0, -1, -2, -1, 0]
DY = [-1, 0, 1, 2, 1, 0, -1, -2]
# @TERRAIN move column of the Original rules (Desert .. Ocean).
MOVE_COST = (1, 1, 1, 2, 2, 3, 1, 2, 2, 2, 1)
# Probe unit types: id -> (domain, moves, hold).
UNIT_TYPES = {
    20: (0, 1, 0), 21: (0, 2, 0), 22: (0, 3, 0),
    30: (2, 3, 0), 31: (2, 3, 1), 32: (2, 3, 2), 33: (2, 4, 3), 34: (2, 5, 4),
}
LAND_TYPES = [t for t, (d, _, _) in UNIT_TYPES.items() if d == 0]
SHIP_TYPES = [t for t, (d, _, _) in UNIT_TYPES.items() if d == 2]
# UI, animation, network and debug helpers: address -> bytes the callee pops.
STUBS = {
    0x4029F0: 0,  # message pump
    0x41F704: 0,  # unit move animation
    0x41F4B8: 0,  # unit picture
    0x467D19: 0,  # tile redraw
    0x4EDE27: 0x10,  # unit panel refresh
    0x45711A: 0,  # multiplayer message
    0x58FA3B: 0, 0x58FA59: 0, 0x58FA88: 0,  # debug log
}
KINDS = ("board", "carry", "depart", "arrive", "unload", "beach", "walk", "unload-command")
UNLOAD, ACTIVATE = 0x549B3D, 0x472ADA
ORDERS = (0xFF, 0xFF, 3, 3, 2, 1)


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
        self.popups, self.draws, self.rand = [], 0, 0
        for address, pop in STUBS.items():
            cpu.hook_add(UC_HOOK_CODE, self._stub(pop), begin=address, end=address)
        cpu.hook_add(UC_HOOK_CODE, self._rand, begin=RAND, end=RAND)
        cpu.hook_add(UC_HOOK_CODE, self._popup, begin=POPUP, end=POPUP)
        cpu.hook_add(UC_HOOK_CODE, self._choose, begin=CHOOSE, end=CHOOSE)
        cpu.hook_add(UC_HOOK_CODE, self._activate, begin=ACTIVATE, end=ACTIVATE)
        self.activated = None
        self.choice = 0
        self.trace = []
        if os.environ.get("SEA_DEBUG"):
            cpu.hook_add(UC_HOOK_CODE, self._trace)

    def _trace(self, cpu, address, size, _):
        if size == 5 and cpu.mem_read(address, 1)[0] == 0xE8:
            rel = struct.unpack("<i", cpu.mem_read(address + 1, 4))[0]
            self.trace.append((address, (address + 5 + rel) & 0xFFFFFFFF))
            del self.trace[:-40]

    def _return(self, cpu, value, pop=0):
        esp = cpu.reg_read(self.sp)
        cpu.reg_write(self.ax, value & 0xFFFFFFFF)
        cpu.reg_write(self.sp, esp + 4 + pop)
        cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])

    def _stub(self, pop):
        def hook(cpu, _address, _size, _):
            self._return(cpu, 0, pop)
        return hook

    def _rand(self, cpu, _address, _size, _):
        self.draws += 1
        self._return(cpu, self.rand)

    def _popup(self, cpu, _address, _size, _):
        key = struct.unpack("<I", cpu.mem_read(cpu.reg_read(self.sp) + 4, 4))[0]
        self.popups.append(bytes(cpu.mem_read(key, 32)).split(b"\0")[0].decode("latin1"))
        self._return(cpu, 0)

    def _choose(self, cpu, _address, _size, _):
        key = struct.unpack("<I", cpu.mem_read(cpu.reg_read(self.sp) + 4, 4))[0]
        self.popups.append(bytes(cpu.mem_read(key, 32)).split(b"\0")[0].decode("latin1")
                           + f"={self.choice}")
        self._return(cpu, self.choice)

    def _activate(self, cpu, _address, _size, _):
        self.activated = self.r(ACTIVE, "<h")
        self._return(cpu, 0)

    def reset(self):
        self.cpu.mem_write(0x400000, self.pristine)

    def w(self, address, value, fmt):
        self.cpu.mem_write(address, struct.pack(fmt, value))

    def r(self, address, fmt):
        return struct.unpack(fmt, self.cpu.mem_read(address, struct.calcsize(fmt)))[0]

    def call(self, routine, *args):
        self.popups, self.draws = [], 0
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


def window(origin):
    """The on-map tiles within 4 of the origin in x and y, row-major: the only
    tiles that may be land (the rest of the map is ocean)."""
    ox, oy = origin
    return [(x, y) for y in range(oy - 4, oy + 5) for x in range(ox - 4, ox + 5)
            if (x + y) % 2 == 0]


def random_case(rng, kind):
    origin = (rng.randrange(4, 16), rng.randrange(4, 16))
    if (origin[0] + origin[1]) % 2:
        origin = (origin[0] + 1, origin[1])
    direction = rng.randrange(8)
    dest = (origin[0] + DX[direction], origin[1] + DY[direction])
    terrain = {t: OCEAN for t in tiles_on_map()}
    for t in window(origin):
        terrain[t] = rng.randrange(10) if rng.random() < 0.4 else OCEAN
    origin_land = kind in ("board", "depart", "walk")
    if kind == "unload-command":
        dest = origin
    dest_land = kind in ("arrive", "unload", "beach", "walk")
    terrain[origin] = rng.randrange(10) if origin_land else OCEAN
    terrain[dest] = rng.randrange(10) if dest_land else OCEAN
    city = origin if kind == "depart" else dest if kind == "arrive" else None
    mover_ship = kind in ("carry", "depart", "arrive", "beach") or (
        kind == "unload-command" and rng.random() < 0.8)
    units = []

    def unit(typ, at, orders):
        moves = 3 * UNIT_TYPES[typ][1]
        units.append({"type": typ, "at": at, "orders": orders,
                      "spent": rng.choice((0, 0, rng.randrange(moves)))})

    unit(rng.choice(SHIP_TYPES if mover_ship else LAND_TYPES), origin, 0xFF)
    # Ships on every ocean tile that holds land units, then land units.
    for at, land in ((origin, origin_land), (dest, dest_land))[:1 if dest == origin else 2]:
        if not land or at == city:
            for _ in range(rng.choice((0, 1, 1, 2, 3)) if at == origin and not mover_ship
                           else rng.choice((0, 1, 2))):
                if not land or at == city:
                    unit(rng.choice(SHIP_TYPES), at, rng.choice(ORDERS))
        if kind == "board" and at == dest and not any(u["at"] == dest for u in units):
            if rng.random() < 0.8:
                unit(rng.choice(SHIP_TYPES), dest, 0xFF)
        has_ship = any(u["at"] == at and u["type"] in SHIP_TYPES for u in units)
        if land or has_ship:
            for _ in range(rng.choice((0, 1, 2, 3, 4, 5))):
                unit(rng.choice(LAND_TYPES), at, rng.choice(ORDERS))
    if kind in ("unload", "unload-command") and not any(u["at"] == origin and u["type"] in SHIP_TYPES
                                    for u in units[1:]):
        unit(rng.choice(SHIP_TYPES[1:]), origin, 0xFF)
    order = list(range(len(units)))
    rng.shuffle(order)
    order.remove(0)
    order.insert(rng.randrange(len(order) + 1), 0)
    slots = rng.sample(range(SLOTS), len(units))
    for slot, u in zip(slots, units):
        u["slot"] = slot
    # Word +0x14 of a land unit: the carrying ship's slot for cargo
    # (written on boarding), else the Go To destination x or -1.
    for u in units:
        u["word14"] = -1
        if u["type"] in LAND_TYPES and u is not units[0]:
            ships = [v["slot"] for v in units if v["at"] == u["at"] and v["type"] in SHIP_TYPES]
            u["word14"] = rng.choice([-1, -1, rng.randrange(SLOTS)] + ships * 2)
    return {"kind": kind, "terrain": terrain, "city": city, "units": units,
            "placement": [units[i]["slot"] for i in order], "direction": direction,
            "rand": rng.randrange(0, 0x8000), "choice": rng.randrange(2)}


def stack(o, at):
    """The tile's stack, head to tail, from the original links."""
    head = None
    for slot in range(SLOTS):
        base = UNITS + 40 * slot
        if o.r(base + 0x1E, "<I") and (o.r(base, "<h"), o.r(base + 2, "<h")) == at \
                and o.r(base + 0x1A, "<h") < 0:
            head = slot
    order = []
    while head is not None and head >= 0 and len(order) <= SLOTS:
        order.append(head)
        head = o.r(UNITS + 40 * head + 0x1C, "<h")
    return order


def setup(o, case):
    o.reset()
    o.w(0x5F5EB8, 3, "<B")
    o.cpu.mem_write(0x607736, b"\xff\xff" * 28)
    o.w(GAME_FLAGS, 0, "<H")
    o.w(MAP_W, W, "<h")
    o.w(MAP_H, H, "<h")
    o.w(MAP_AREA, (W // 2) * H, "<h")
    o.w(CUR_MAP, 0, "<i")
    o.w(TILES, TILE_BASE, "<I")
    o.w(TURN, 37, "<h")
    for terrain, cost in enumerate(MOVE_COST):
        o.w(TERRAIN + 24 * terrain, cost, "<B")
    for civ in range(8):
        o.w(0x5DEAD0 + 4 * civ, HEAP + 0x400 * civ, "<I")
    tiles = bytearray((W // 2) * H * 6)
    for t in tiles_on_map():
        off = stored(*t) * 6
        tiles[off] = case["terrain"][t]
        tiles[off + 3] = 1 if case["terrain"][t] != OCEAN else 2
        tiles[off + 4] = 0xFF
        tiles[off + 5] = 0xF0
    if case["city"]:
        off = stored(*case["city"]) * 6
        tiles[off + 1] |= 0x02
        tiles[off + 5] = OWNER << 4
    o.cpu.mem_write(TILE_BASE, bytes(tiles))
    o.cpu.mem_write(CITIES, bytes(92 * 8))
    o.w(CITY_COUNT, 8, "<h")
    if case["city"]:
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, *case["city"], 0)
        rec[0x0A] = OWNER
        rec[0x0B] = 3
        rec[0x0F + OWNER] = 1
        struct.pack_into("<I", rec, 0x56, 900)
        o.cpu.mem_write(CITIES, bytes(rec))
    for typ, (domain, moves, hold) in UNIT_TYPES.items():
        rec = bytearray(40)
        rec[9], rec[10], rec[0x0C], rec[0x0D], rec[0x0E], rec[0x0F] = domain, 3 * moves, 1, 1, 10, 1
        rec[0x11] = hold
        o.cpu.mem_write(TYPES + 40 * typ, bytes(rec))
    o.cpu.mem_write(UNITS, bytes(40 * SLOTS))
    o.w(0x607660, SLOTS, "<h")
    o.w(0x607666, SLOTS, "<h")
    o.w(0x67A6E0, OWNER, "<i")
    o.w(0x607655, OWNER, "<B")  # current player
    o.w(HUMAN_MASK, 1 << OWNER, "<B")
    o.w(0x607657, 0, "<B")
    by_slot = {u["slot"]: u for u in case["units"]}
    for slot in case["placement"]:
        u = by_slot[slot]
        rec = bytearray(40)
        struct.pack_into("<hh", rec, 0, -1, -1)
        rec[8], rec[9], rec[0x12] = u["type"], OWNER, 0xFF
        struct.pack_into("<hh", rec, 0x14, -1, -1)
        struct.pack_into("<hh", rec, 0x1A, -1, -1)
        struct.pack_into("<I", rec, 0x1E, 100 + slot)
        o.cpu.mem_write(UNITS + 40 * slot, bytes(rec))
        o.call(PLACE, slot, *u["at"], 0, 0)
        o.w(UNITS + 40 * slot + 10, u["spent"], "<B")
        o.w(UNITS + 40 * slot + 0x11, u["orders"], "<B")
        o.w(UNITS + 40 * slot + 0x14, u["word14"], "<h")
    o.w(ACTIVE, case["units"][0]["slot"], "<h")
    o.rand = case["rand"]
    o.choice = case["choice"]


def unit_state(o, slot):
    base = UNITS + 40 * slot
    return (o.r(base, "<h"), o.r(base + 2, "<h"), o.r(base + 0x11, "<B"),
            o.r(base + 10, "<B"), o.r(base + 6, "<H"), o.r(base + 0x14, "<h"), o.r(base + 0x16, "<h"))


def run(binary, count):
    o = Original(binary)
    rng = random.Random(563)
    lines = []
    for i in range(count):
        kind = KINDS[i % len(KINDS)]
        case = random_case(rng, kind)
        setup(o, case)
        mover = case["units"][0]
        origin = mover["at"]
        dest = origin if kind == "unload-command" else \
            (origin[0] + DX[case["direction"]], origin[1] + DY[case["direction"]])
        before = {"origin": stack(o, origin), "dest": stack(o, dest)}
        o.activated = None
        try:
            if kind == "unload-command":
                o.call(UNLOAD)
                result = -1 if o.activated is None else o.activated
            else:
                result = o.call(MOVE, mover["slot"], case["direction"], 3)
        except Exception:
            print("case", i, kind, [(hex(a), hex(b)) for a, b in o.trace[-15:]])
            raise
        after = {s["slot"]: unit_state(o, s["slot"]) for s in case["units"]}
        outcome = {"result": result, "popups": o.popups, "draws": o.draws, "units": after,
                   "origin": stack(o, origin), "dest": stack(o, dest)}
        lines.append(encode(case, before, outcome))
    return lines


def joined(values):
    return "+".join(map(str, values)) or "-"


def encode(case, before, outcome):
    terrain = "".join("0123456789o"[case["terrain"][t]]
                      for t in window(case["units"][0]["at"]))
    mover = case["units"][0]
    units = joined(f"{u['slot']},{u['type']},{u['at'][0]},{u['at'][1]},{u['orders']},{u['spent']},{u['word14']}"
                   for u in case["units"])
    after = joined(",".join(map(str, (s, *state))) for s, state in sorted(outcome["units"].items()))
    city = f"{case['city'][0]},{case['city'][1]}" if case["city"] else "-"
    return " ".join(map(str, [
        case["kind"], terrain, city, mover["slot"], case["direction"], case["rand"], case["choice"], units,
        joined(before["origin"]), joined(before["dest"]),
        outcome["result"], joined(outcome["popups"]), outcome["draws"], after,
        joined(outcome["origin"]), joined(outcome["dest"])]))


HEADER = (
    "# kind terrain(the mover's 9x9 window, on-map tiles row-major, 'o' ocean; ocean elsewhere) "
    "city mover direction rand choice "
    "units(slot,type,x,y,orders,spent,word14; mover first) origin_stack dest_stack "
    "-> result popups rand_draws units_after(slot,x,y,orders,spent,attr,word14,word16) origin_stack dest_stack\n"
    "# types: " + " ".join(f"{t}:domain{d},moves{m},hold{h}" for t, (d, m, h) in UNIT_TYPES.items())
    + "\n# terrain move costs: " + ",".join(map(str, MOVE_COST)) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path, help="JSON summary")
    parser.add_argument("--vectors", type=Path, help="one case per line")
    parser.add_argument("--cases", type=int, default=800, help="contexts, 100 per kind")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    report = {
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x54c69b (flags 3)",
        "placement": "0x569856",
        "replacement_callees": {
            "0x5b11d0": "CRT rand: returns the case's value; draws counted",
            "0x40cf90": "message box: key recorded, returns 0",
            "0x436000": "choice dialog (LANDFALL...): key recorded, returns the case's choice",
            "0x4029f0": "message pump (UI)", "0x41f704": "unit move animation (UI)",
            "0x41f4b8": "unit picture (UI)", "0x467d19": "tile redraw (UI)",
            "0x4ede27": "unit panel refresh (UI)", "0x45711a": "multiplayer message (network)",
            "0x58fa3b/0x58fa59/0x58fa88": "debug log",
        },
        "cases": len(lines),
        "kinds": {k: sum(1 for l in lines if l.startswith(k + " ")) for k in KINDS},
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
        "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"cases": report["cases"], "vectors_sha256": report["vectors_sha256"]}))


if __name__ == "__main__":
    main()
