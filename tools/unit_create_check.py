#!/usr/bin/env python3
"""Original unit creation 0x56a1c0(type, civ, x, y, map) (#566), executed whole from the unpatched
civ2.bak under Unicorn.

The routine takes the first free slot of the unit table (or appends one, within the limits of
`engine::allocation`), counts the unit for its civ (the word `0x5f690e` for the types whose role is
at most 4, the per-type byte `0x5f6980`, the dword `0x5f5a98`), gives it the next unit id
(`0x5d1500`), fills its 40-byte record, finds the nearest city by `0x42ffcc` (a civ's unit takes it
as its home when that city is the civ's own), places the unit (`0x569856`), refreshes it
(`0x41f704`) and, for a human's unit after turn 0, shows the first-unit notices and remembers them
in the word `0x607644`.

Run unchanged: the routine and the nearest-city search `0x42ffcc` -> `0x435dd0` with the distance
`0x566dad`. Replaced callees (recorded; the vectors hold addresses, never the game's text): the
placement `0x569856` (`place:`), the refresh `0x41f704` (`refresh:`), the notice `0x477090`
(`notice:`) and the box `0x40cf90` (`box:`). The network branches (`[0x607652] >= 3`) are not run.
Every case is a seed (`Lcg`); the Rust replay draws the same numbers in the same order. The vectors
hold synthetic numbers only.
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

ROUTINE = 0x56A1C0
UNITS, UNIT_STRIDE, UNIT_COUNT = 0x607C58, 40, 0x607666
CIVS, STRIDE = 0x5F5A00, sc.CIV_STRIDE
TYPE_A, TYPE_ROLE = 0x5F4709, 0x5F4712
HUMAN, NET, TURN, HELP, TUTORIAL, TEXT_ID = 0x60765B, 0x607652, 0x607648, 0x60763B, 0x607644, 0x5D0A14
ID_COUNTER, BUILT, BUSY = 0x5D1500, 0x5F5A98, 0x65BE1C
CITIES, CITY_COUNT = sc.CITIES, sc.CITY_COUNT
REGIONS = ((0x5D1500, 0x5D1504), (0x5F5A00, 0x5FD150), (0x607640, 0x607670),
           (0x607C58, 0x61BC58), (0x65BE1C, 0x65BE20))
PLACE, REFRESH, NOTICE, BOX = 0x569856, 0x41F704, 0x477090, 0x40CF90


class Lcg:
    """The case generator both this probe and the Rust replay use (seed -> the whole case)."""

    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF

    def next(self):
        self.x = (self.x * 1664525 + 1013904223) & 0xFFFFFFFF
        return self.x >> 16

    def below(self, n):
        return self.next() % n


def random_case(seed):
    g = Lcg(seed)
    kind = g.below(61)
    civ = g.below(8)
    width = 2 * (4 + g.below(8))
    height = 4 + g.below(8)
    x = g.below(width)
    y = g.below(height)
    map_ = g.below(2)
    net = (0, 0, 0, 1, 2)[g.below(5)]
    human = g.below(256)
    if g.below(2):
        human |= 1 << civ
    else:
        human &= ~(1 << civ) & 0xFF
    turn = (0, 0, 1, 5, 30, 120)[g.below(6)]
    shape = g.below(10)
    if shape == 8:
        count = (0x7F7, 0x7F8, 0x7FF, 0x800)[g.below(4)]
    elif shape == 9:
        count = 0
    elif shape == 7:
        count = 6
    else:
        count = g.below(14)
    full = shape in (7, 8)
    live = [True if full else g.below(4) != 0 for _ in range(count)]
    civ_units = (0, 1, 2, 3, 0x79B, 0x79C, 0x79D, 50)[g.below(8)]
    type_count = (0, 1, 7, 255)[g.below(4)]
    built = (0, 5, 999, 0xFFFFFFFF)[g.below(4)]
    id_counter = (0, 1, 77777, 0xFFFFFFFF)[g.below(4)]
    tutorial = g.below(65536)
    if g.below(4) != 0:
        tutorial &= ~0x16 & 0xFFFF
    help_byte = g.below(256)
    text_id = g.below(500)
    kind_a = [(0, 1, 2, 3, -1, 5)[g.below(6)] for _ in range(61)]
    role = [g.below(12) - 1 for _ in range(61)]
    flat = g.below(3) == 0
    cities = []
    for _ in range(g.below(7)):
        cx = g.below(width)
        cy = g.below(height)
        cmap = g.below(2)
        owner = civ if g.below(2) else g.below(8)
        cities.append((cx, cy, cmap, owner, g.below(5) != 0))
    return {"seed": seed, "kind": kind, "civ": civ, "w": width, "h": height, "x": x, "y": y,
            "map": map_, "net": net, "human": human, "turn": turn, "count": count, "live": live,
            "civ_units": civ_units, "type_count": type_count, "built": built,
            "id_counter": id_counter, "tutorial": tutorial, "help": help_byte,
            "text_id": text_id, "kind_a": kind_a, "role": role, "flat": flat, "cities": cities}


class Original(sc.Original):
    FIRST_STOP = 3

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
        for address, argc in ((PLACE, 5), (REFRESH, 2), (NOTICE, 3)):
            self.cpu.hook_add(UC_HOOK_CODE, self._record(address, argc), begin=address, end=address)
        self.writes = []
        for lo, hi in REGIONS:
            self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=lo, end=hi - 1)

    def _write(self, _cpu, _access, address, size, value, _user):
        self.writes.append((address, size, value & ((1 << (8 * size)) - 1)))

    def _stub(self, address, pop):
        if address != BOX:
            return super()._stub(address, pop)

        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<3i", cpu.mem_read(esp + 4, 12))
            self.calls.append(f"box:{args[0]:x}")
            cpu.reg_write(self.ax, 0)
            cpu.reg_write(self.sp, esp + 4)
            cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])
        return hook

    def _record(self, address, argc):
        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            a = struct.unpack(f"<{argc}i", cpu.mem_read(esp + 4, 4 * argc))
            if address == PLACE:
                self.calls.append(f"place:{a[0]}:{a[1]}:{a[2]}:{a[3]}:{a[4]}")
            elif address == REFRESH:
                self.calls.append(f"refresh:{a[0]}:{a[1]}")
            else:
                self.calls.append(f"notice:{a[0]}:{a[1]:x}:{a[2]}")
            cpu.reg_write(self.ax, 0)
            cpu.reg_write(self.sp, esp + 4)
            cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])
        return hook

    def setup(self, c):
        self.reset()
        self.w(NET, c["net"], "<B")
        self.w(HUMAN, c["human"], "<B")
        self.w(TURN, c["turn"], "<h")
        self.w(HELP, c["help"], "<B")
        self.w(TUTORIAL, c["tutorial"], "<H")
        self.w(TEXT_ID, c["text_id"], "<i")
        self.w(ID_COUNTER, c["id_counter"], "<I")
        self.w(UNIT_COUNT, c["count"], "<h")
        table = bytearray(UNIT_STRIDE * max(c["count"], 1))
        for slot, live in enumerate(c["live"]):
            if live:
                struct.pack_into("<I", table, UNIT_STRIDE * slot + 0x1E, 1000 + slot)
        self.cpu.mem_write(UNITS, bytes(table))
        base = c["civ"] * STRIDE
        self.w(0x5F690E + base, c["civ_units"], "<h")
        self.w(0x5F6980 + base + c["kind"], c["type_count"], "<B")
        self.w(BUILT + 4 * c["civ"], c["built"], "<I")
        for t in range(61):
            self.w(TYPE_A + 40 * t, c["kind_a"][t], "<b")
            self.w(TYPE_ROLE + 40 * t, c["role"][t], "<b")
        self.w(sc.CUR_MAP, 0, "<i")
        self.w(sc.MAP_W, c["w"], "<h")
        self.w(sc.GAME_FLAGS, 0x8000 if c["flat"] else 0, "<H")
        self.cpu.mem_write(CITIES, bytes(92 * 8))
        for slot, (cx, cy, cmap, owner, live) in enumerate(c["cities"]):
            rec = bytearray(92)
            struct.pack_into("<hhh", rec, 0, cx, cy, cmap)
            rec[0x0A] = owner
            struct.pack_into("<I", rec, 0x56, 1000 + slot if live else 0)
            self.cpu.mem_write(CITIES + 92 * slot, bytes(rec))
        self.w(CITY_COUNT, len(c["cities"]), "<h")

    def run_case(self, c):
        self.setup(c)
        self.writes = []
        self.case = c
        self.call(ROUTINE, c["kind"], c["civ"], c["x"], c["y"], c["map"])
        result = struct.unpack("<i", struct.pack("<I", self.cpu.reg_read(self.ax)))[0]
        final = {}
        for address, size, value in self.writes:
            for k in range(size):
                final[address + k] = (value >> (8 * k)) & 0xFF
        return result, final, list(self.calls)


def encode(c, out):
    result, writes, calls = out
    w = ",".join(f"{a:x}={v:x}" for a, v in sorted(writes.items())) or "-"
    return (f"{c['seed']} {c['kind']} {c['civ']} {c['x']} {c['y']} {c['map']} -> {result} {w} "
            f"{','.join(calls) or '-'}")


HEADER = ("# seed type civ x y map -> slot (-1 refused) writes(addr=byte, final values) calls. The seed "
          "draws the whole case (Lcg of tools/unit_create_check.py, replayed by engine::unit_create)\n")


def run(binary, count, seed0=56000):
    o = Original(binary)
    cases = [random_case(seed0 + 7 * i) for i in range(count)]
    return cases, [encode(c, o.run_case(c)) for c in cases]


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    cases, lines = run(binary, a.count)
    text = HEADER + "\n".join(lines) + "\n"
    outcome = {"refused": 0, "appended": 0, "reused": 0, "home": 0, "notices": 0, "boxes": 0}
    for c, line in zip(cases, lines):
        result = int(line.split(" -> ")[1].split()[0])
        outcome["refused"] += result < 0
        outcome["appended"] += result >= 0 and result == c["count"]
        outcome["reused"] += 0 <= result < c["count"]
        outcome["notices"] += "notice:" in line
        outcome["boxes"] += "box:" in line
        if result >= 0:
            written = dict(w.split("=") for w in line.split(" -> ")[1].split()[1].split(","))
            outcome["home"] += written.get(f"{0x607C6A + 40 * result:x}", "ff") != "ff"
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x56a1c0 unit creation", "cases": a.count, "outcomes": outcome,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
