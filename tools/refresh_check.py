#!/usr/bin/env python3
"""Original unit refresh 0x41f704(slot, notify) (#566), executed whole from the unpatched civ2.bak
under Unicorn, from its first instruction to its return.

The routine is what the game runs after a unit moves, is created or changes owner: it takes the
unit's civ and position, and then (1) for civ 0 copies the tile's explored mask into the unit's
visibility byte, (2) sweeps the 25 tiles of the unit's sight, marking each explored for the civ
(`0x5711c9`) and, for a civ other than 0, refreshing the civ's remembered improvement byte
(`0x571819`), (3) looks at the 8 neighbours for cities (the city's knowledge mask and remembered size
`0x42fa90`, the unit's stack made visible `0x56aebe`) and foreign stacks (the same the other way
round, the sentry/goto wakes `0x41f63d`/`0x41f5e4`, first contacts `0x526aca`, AI sighting notes
`0x4796d0`), (4) does the same for the 16 outer tiles for units and cities with extended sight, and
(5) tells the human player what was newly seen (`0x467c89`, `0x467d19`, `0x467d9d`, the network
messages `0x490851`/`0x45711a`).

Run unchanged: the routine and the map/stack/city helpers `0x4030f0`, `0x56fff0`, `0x57008f`, `0x57012c`,
`0x57042e`, `0x570599`, `0x5702cd`, `0x566ae2`, `0x5691ed` with `0x56909a`/`0x568fdf`, `0x42fe9b`, `0x56b64b`,
`0x42fa90`, `0x56aebe` with `0x56ae5b`, the wakes `0x41f5e4`/`0x41f63d`, `0x5711c9` and `0x571819`.
Replaced (recorded in the call list, with their arguments): the conversation `0x526aca`, the AI sighting note `0x4796d0`, the messages `0x467c89`,
`0x467d19`, `0x467d9d`, `0x490851`, `0x45711a`, and the redraw bracket `0x571972`/`0x5719c8`; the stack integrity check `0x568860` (slice 2) is
answered 1 and not logged, because the stack walkers call it at every step (the cases hold consistent
stacks). The network
globals `0x65b857`/`0x65bbf9`/`0x65bbfa` stay 0, so the tile writers' network sends do nothing. One map
(`[0x5de648] == 0`). Every case is a seed (`Lcg`); the Rust replay draws the same numbers in the same
order. The vectors hold synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import steal_tech_check as sc  # noqa: E402

ROUTINE = 0x41F704
UNITS, UNIT_STRIDE, UNIT_COUNT = 0x607C58, 40, 0x607666
CITIES, CITY_STRIDE, CITY_COUNT = 0x5FD150, 92, 0x607668
TYPES = 0x5F4700
TREATY = 0x5F68C8  # civ a, civ b: + 3348 * a + 4 * b
NET, HUMAN, ACTIVE, BYTE57 = 0x607652, 0x60765B, 0x67A6E0, 0x607657
WORD640, WORD5E50, TURN, GAME_FLAGS = 0x607640, 0x5F5E50, 0x607648, 0x607638
MAP_W, MAP_H = 0x6705A0, 0x6705A2
ACTIVE_PTR, SELECTOR, CACHES = 0x5DEAA8, 0x5DE648, 0x5DEAD0
BUFFER, CACHE_BASE, CACHE_STEP = 0x740000, 0x720000, 0x1000
REGIONS = ((0x5C0000, 0x6B0000), (0x700000, 0x800000))
# callee -> number of arguments recorded
RECORDED = {0x467D19: 2, 0x467C89: 5, 0x467D9D: 2, 0x490851: 5, 0x45711A: 10, 0x526ACA: 5,
            0x4796D0: 6, 0x571972: 0, 0x5719C8: 0, 0x568860: 1}


class Lcg:
    """The case generator both this probe and the Rust replay use (seed -> the whole case)."""

    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF

    def next(self):
        self.x = (self.x * 1664525 + 1013904223) & 0xFFFFFFFF
        return self.x >> 16

    def below(self, n):
        return self.next() % n


OFFSETS = None  # read from the executable's tables 0x5d1620/0x5d1650 by the caller


def random_case(seed):
    g = Lcg(seed)
    width = 2 * (3 + g.below(4))
    height = 4 + g.below(5)
    flat = g.below(2)
    net = g.below(5)
    human = (0, 1 << g.below(8), g.below(256), 0xFF)[g.below(4)]
    active = g.below(8)
    byte57 = g.below(2)
    word640 = (0, 0x80, 0x80, 0x100)[g.below(4)]
    word5e50 = (0, 8, 8, 0x10)[g.below(4)]
    turn = (0, 0, 1, 5)[g.below(4)]
    notify = g.below(2)
    types = []
    for _ in range(10):
        flags = 0
        for bit in (1, 8, 0x4000, 0x10):
            if g.below(3) == 0:
                flags |= bit
        types.append({"flags": flags, "domain": g.below(4), "attack": g.below(10),
                      "role": (0, 1, 1, 2, 5, 6, 7)[g.below(7)]})
    treaty = [[(0, 1, 4, 5, 8, 9, 12, 13, 0x2000, g.below(16))[g.below(10)] for _ in range(8)]
              for _ in range(8)]
    # Tiles: 6-byte records of the active map.
    cells = (width // 2) * height
    tiles = []
    for _ in range(cells):
        terrain = 10 if g.below(3) == 0 else g.below(10)
        flags = (0, 0, 1, 2, 3, 0x42, 0xC2)[g.below(7)] if g.below(3) else g.below(256)
        explored = (0, 0xFF, g.below(256))[g.below(3)]
        owner = (g.below(9) if g.below(2) else 0xF)
        tiles.append([terrain, flags, g.below(256), g.below(256), explored, owner << 4])
    caches = [[tiles[i][1] if g.below(2) else g.below(256) for i in range(cells)] for _ in range(7)]

    def valid(x, y):
        return 0 <= x < width and 0 <= y < height and (x + y) % 2 == 0

    def pick_near(x, y):
        for _ in range(8):
            dx = g.below(9) - 4
            dy = g.below(9) - 4
            nx, ny = x + dx, y + dy
            if not flat:
                nx %= width
            if valid(nx, ny):
                return nx, ny
        return x, y

    def pick_any():
        for _ in range(8):
            nx, ny = g.below(width), g.below(height)
            if valid(nx, ny):
                return nx, ny
        return 0, 0

    sx, sy = pick_any()
    count = 1 + g.below(9)
    units = []
    for i in range(count):
        if i == 0:
            ux, uy = sx, sy
        elif g.below(4):
            ux, uy = pick_near(sx, sy)
        else:
            ux, uy = pick_any()
        owner = g.below(8) if i else (g.below(8) if g.below(5) else 0)
        units.append({"x": ux, "y": uy, "owner": owner,
                      "type": g.below(10), "order": (255, 255, 3, 3, 0x0C, 0x1C, 4, 1, 2, 2)[g.below(10)],
                      "vis": (0, 0, g.below(256))[g.below(3)], "live": g.below(6) != 0})
    units[0]["live"] = True
    slot = 0 if g.below(2) else g.below(count)
    if slot:
        units[0], units[slot] = units[slot], units[0]
    sx, sy = units[slot]["x"], units[slot]["y"]
    if g.below(2):
        active = units[slot]["owner"]  # the scout's civ is on screen
    # Stacks: units sharing a tile are chained, the head has no previous link.
    order = list(range(count))
    for k in range(count - 1, 0, -1):
        j = g.below(k + 1)
        order[k], order[j] = order[j], order[k]
    prev, nxt, last = [-1] * count, [-1] * count, {}
    for i in order:
        u = units[i]
        if not u["live"]:
            continue
        key = (u["x"], u["y"])
        if key in last:
            prev[i] = last[key]
            nxt[last[key]] = i
        last[key] = i
    for i, u in enumerate(units):
        u["prev"], u["next"] = prev[i], nxt[i]
    cities = []
    for _ in range(g.below(5)):
        cx, cy = pick_near(sx, sy) if g.below(3) else pick_any()
        owner = g.below(8)
        city = {"x": cx, "y": cy, "owner": owner, "live": g.below(6) != 0,
                "known": (0, g.below(256))[g.below(2)], "size": 1 + g.below(20),
                "remembered": [g.below(30) for _ in range(8)], "mark": g.below(5) != 0}
        cities.append(city)
        if city["live"] and city["mark"]:
            idx = (width // 2) * cy + cx // 2
            tiles[idx][1] = (tiles[idx][1] & ~0xC0) | 2
            tiles[idx][5] = (owner << 4) | (tiles[idx][5] & 0xF)
    return {"seed": seed, "w": width, "h": height, "flat": flat, "net": net, "human": human,
            "active": active, "byte57": byte57, "word640": word640, "word5e50": word5e50,
            "turn": turn, "notify": notify, "types": types, "treaty": treaty, "tiles": tiles,
            "caches": caches, "units": units, "slot": slot, "cities": cities}


class Original(sc.Original):
    FIRST_STOP = 3

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
        self.writes = []
        for lo, hi in REGIONS:
            self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=lo, end=hi - 1)
        for address in RECORDED:
            if address not in sc.CDECL:
                self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)

    def _write(self, _cpu, _access, address, size, value, _user):
        self.writes.append((address, size, value & ((1 << (8 * size)) - 1)))

    def _stub(self, address, pop):
        if address not in RECORDED:
            return super()._stub(address, pop)
        count = RECORDED[address]

        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<10i", cpu.mem_read(esp + 4, 40))[:count]
            if address != 0x568860:  # the stack walkers call it often: answered 1, not logged
                self.calls.append(f"{address:x}" + "".join(f":{a}" for a in args))
            cpu.reg_write(self.ax, 1 if address == 0x568860 else 0)
            cpu.reg_write(self.sp, esp + 4)
            cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])
        return hook

    def setup(self, c, offsets):
        self.reset()
        w = self.w
        w(NET, c["net"], "<B")
        w(HUMAN, c["human"], "<B")
        w(ACTIVE, c["active"], "<i")
        w(BYTE57, c["byte57"], "<B")
        w(WORD640, c["word640"], "<H")
        w(WORD5E50, c["word5e50"], "<H")
        w(TURN, c["turn"], "<h")
        w(GAME_FLAGS, 0x8000 if c["flat"] else 0, "<H")
        w(sc.CUR_MAP, 0, "<i")
        w(SELECTOR, 0, "<i")
        w(MAP_W, c["w"], "<h")
        w(MAP_H, c["h"], "<h")
        for i, t in enumerate(c["types"]):
            base = TYPES + 40 * i
            w(base + 4, t["flags"], "<I")
            w(base + 9, t["domain"], "<B")
            w(base + 12, t["attack"], "<B")
            w(base + 18, t["role"], "<B")
        for a in range(8):
            for b in range(8):
                w(TREATY + 3348 * a + 4 * b, c["treaty"][a][b], "<I")
        self.cpu.mem_write(BUFFER, b"".join(bytes(t) for t in c["tiles"]))
        w(ACTIVE_PTR, BUFFER, "<I")
        for civ in range(1, 8):
            address = CACHE_BASE + CACHE_STEP * civ
            w(CACHES + 4 * civ, address, "<I")
            self.cpu.mem_write(address, bytes(c["caches"][civ - 1]))
        w(UNIT_COUNT, len(c["units"]), "<h")
        table = bytearray(UNIT_STRIDE * len(c["units"]))
        for i, u in enumerate(c["units"]):
            base = UNIT_STRIDE * i
            struct.pack_into("<HHH", table, base, u["x"], u["y"], 0)
            table[base + 8] = u["type"]
            table[base + 9] = u["owner"]
            table[base + 11] = u["vis"]
            table[base + 17] = u["order"]
            struct.pack_into("<HH", table, base + 0x1A, u["prev"] & 0xFFFF, u["next"] & 0xFFFF)
            if u["live"]:
                struct.pack_into("<I", table, base + 0x1E, 1000 + i)
        self.cpu.mem_write(UNITS, bytes(table))
        w(CITY_COUNT, len(c["cities"]), "<h")
        table = bytearray(CITY_STRIDE * len(c["cities"]))
        for i, city in enumerate(c["cities"]):
            base = CITY_STRIDE * i
            struct.pack_into("<HHH", table, base, city["x"], city["y"], 0)
            table[base + 10] = city["owner"]
            table[base + 11] = city["size"]
            table[base + 14] = city["known"]
            table[base + 15:base + 23] = bytes(city["remembered"])
            if city["live"]:
                struct.pack_into("<I", table, base + 86, 2000 + i)
        self.cpu.mem_write(CITIES, bytes(table))

    def run_case(self, c):
        self.setup(c, None)
        self.writes = []
        self.case = c
        self.call(ROUTINE, c["slot"], c["notify"])
        final = {}
        for address, size, value in self.writes:
            for k in range(size):
                final[address + k] = (value >> (8 * k)) & 0xFF
        return final, list(self.calls)


def encode(c, out):
    writes, calls = out
    w = ",".join(f"{a:x}={v:x}" for a, v in sorted(writes.items())) or "-"
    return f"{c['seed']} {c['slot']} {c['notify']} -> {w} {' '.join(calls) or '-'}"


HEADER = ("# seed slot notify -> writes(addr=byte, final values) calls (callee:args, space separated). The "
          "seed draws the whole case (Lcg of tools/refresh_check.py, replayed by engine::refresh)\n")


def run(binary, count, seed0=91000):
    o = Original(binary)
    cases = [random_case(seed0 + 13 * i) for i in range(count)]
    return cases, [encode(c, o.run_case(c)) for c in cases]


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=4000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    cases, lines = run(binary, a.count)
    text = HEADER + "\n".join(lines) + "\n"
    stats = {}
    for line in lines:
        body = line.split(" -> ")[1]
        for name in ("4796d0", "526aca", "467c89", "467d19", "467d9d", "490851", "45711a"):
            if f" {name}" in " " + body:
                stats[name] = stats.get(name, 0) + 1
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x41f704 unit refresh", "cases": a.count, "cases_calling": stats,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
