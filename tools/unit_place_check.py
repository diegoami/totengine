#!/usr/bin/env python3
"""Original unit placement 0x569856(slot, x, y, map, notify) (#566), executed whole from the unpatched
civ2.bak under Unicorn, with its stack search 0x569113 and head walk 0x56909a.

The routine puts a unit on a tile: it looks for a live unit of the same owner already standing there
(`0x569113`, the lowest slot), walks that unit's stack back to its head (`0x56909a`: the previous-link
word `+0x1a` until it is -1), sets the new unit's position (words `+0`, `+2`, `+4`) and links it in
front of that head (its next link `+0x1c` is the head, the head's previous link `+0x1a` is the new
unit). On an empty tile instead (no same-owner unit), it marks the tile's unit flag (byte `+1`, bit 1)
and gives the tile the unit's owner (the high nibble of byte `+5`, 0xf when the owner byte is outside
0..8) when the tile is inside the map.

Run unchanged: the routine, `0x569113`, `0x56909a`, the bounds test `0x4030f0` and the tile accessor
`0x56fff0`. Replaced (recorded): the stack integrity check `0x568860` (`check:slot`; it only repairs
broken lists, so it answers 1 and the cases hold consistent stacks). The network branches
(`[0x607652] >= 3`) are not run. Every case is a seed (`Lcg`); the Rust replay draws the same numbers
in the same order. The vectors hold synthetic numbers only.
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

ROUTINE = 0x569856
UNITS, UNIT_STRIDE, UNIT_COUNT = 0x607C58, 40, 0x607666
NET, BUSY = 0x607652, 0x65BE3C
ACTIVE_PTR, MAP_PTRS = 0x5DEAA8, 0x6762E8
BUFFER, BUFFER_STEP = 0x740000, 0x10000  # the active map's tiles, then map 1's
REGIONS = ((0x607C58, 0x61BC58), (0x65BE3C, 0x65BE40), (0x740000, 0x760000))
CHECK = 0x568860


class Lcg:
    """The case generator both this probe and the Rust replay use (seed -> the whole case)."""

    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF

    def next(self):
        self.x = (self.x * 1664525 + 1013904223) & 0xFFFFFFFF
        return self.x >> 16

    def below(self, n):
        return self.next() % n


def tile_record(g):
    flags = (0x00, 0x01, 0x02, 0x03, 0x42, 0xC2, 0x80)[g.below(7)] if g.below(2) else g.below(256)
    return bytes([g.below(256), flags, g.below(256), g.below(256), g.below(256), g.below(256)])


def random_case(seed):
    g = Lcg(seed)
    width = 2 * (3 + g.below(4))
    height = 3 + g.below(4)
    net = g.below(3)
    notify = g.below(2)
    map_ = g.below(2)
    count = 1 + g.below(14)
    slot = g.below(count)
    owner = (0, 1, 2, 3, 7, 8, 9, 200)[g.below(8)]
    if g.below(6) == 0:
        x = g.below(width + 4) - 2
        y = g.below(height + 4) - 2
    else:
        x = g.below(width)
        y = g.below(height)
    units = []
    for _ in range(count):
        ux = x if g.below(2) else g.below(width)
        uy = y if g.below(2) else g.below(height)
        umap = map_ if g.below(4) else g.below(2)
        uowner = owner if g.below(2) else (0, 1, 2, 3, 7, 8, 9, 200)[g.below(8)]
        live = g.below(5) != 0
        units.append({"x": ux, "y": uy, "map": umap, "owner": uowner, "live": live})
    units[slot]["live"] = True
    # Order the units of every (x, y, map, owner) group into a stack; the new unit stands alone.
    order = list(range(count))
    for k in range(count - 1, 0, -1):
        j = g.below(k + 1)
        order[k], order[j] = order[j], order[k]
    prev = [-1] * count
    nxt = [-1] * count
    last = {}
    for i in order:
        u = units[i]
        if not u["live"] or i == slot:
            continue
        key = (u["x"], u["y"], u["map"], u["owner"])
        if key in last:
            prev[i] = last[key]
            nxt[last[key]] = i
        last[key] = i
    # The stack's head is the unit with no previous link: the walk goes from any member to it.
    for i, u in enumerate(units):
        u["prev"] = prev[i]
        u["next"] = nxt[i]
    records = [[tile_record(g) for _ in range(width // 2 * height + width // 2 + 2)] for _ in range(2)]
    return {"seed": seed, "w": width, "h": height, "net": net, "notify": notify, "map": map_,
            "slot": slot, "owner": owner, "x": x, "y": y, "units": units, "records": records}


class Original(sc.Original):
    FIRST_STOP = 3

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_MEM_WRITE
        self.writes = []
        for lo, hi in REGIONS:
            self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=lo, end=hi - 1)

    def _write(self, _cpu, _access, address, size, value, _user):
        self.writes.append((address, size, value & ((1 << (8 * size)) - 1)))

    def _stub(self, address, pop):
        if address != CHECK:
            return super()._stub(address, pop)

        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            arg = struct.unpack("<i", cpu.mem_read(esp + 4, 4))[0]
            self.calls.append(f"check:{arg}")
            cpu.reg_write(self.ax, 1)
            cpu.reg_write(self.sp, esp + 4)
            cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])
        return hook

    def setup(self, c):
        self.reset()
        self.w(NET, c["net"], "<B")
        self.w(sc.CUR_MAP, 0, "<i")
        self.w(sc.MAP_W, c["w"], "<h")
        self.w(0x6705A2, c["h"], "<h")
        self.w(UNIT_COUNT, len(c["units"]), "<h")
        table = bytearray(UNIT_STRIDE * len(c["units"]))
        for i, u in enumerate(c["units"]):
            base = UNIT_STRIDE * i
            x, y = (0xFFFF, 0xFFFF) if i == c["slot"] else (u["x"] & 0xFFFF, u["y"] & 0xFFFF)
            struct.pack_into("<HHH", table, base, x, y, u["map"])
            table[base + 9] = u["owner"] if i != c["slot"] else c["owner"]
            struct.pack_into("<HH", table, base + 0x1A, u["prev"] & 0xFFFF, u["next"] & 0xFFFF)
            if u["live"]:
                struct.pack_into("<I", table, base + 0x1E, 1000 + i)
        self.cpu.mem_write(UNITS, bytes(table))
        self.w(ACTIVE_PTR, BUFFER, "<I")
        self.w(MAP_PTRS + 4, BUFFER + BUFFER_STEP, "<I")
        for m in range(2):
            self.cpu.mem_write(BUFFER + BUFFER_STEP * m, b"".join(c["records"][m]))

    def run_case(self, c):
        self.setup(c)
        self.writes = []
        self.case = c
        self.call(ROUTINE, c["slot"], c["x"], c["y"], c["map"], c["notify"])
        final = {}
        for address, size, value in self.writes:
            for k in range(size):
                final[address + k] = (value >> (8 * k)) & 0xFF
        return final, list(self.calls)


def encode(c, out):
    writes, calls = out
    w = ",".join(f"{a:x}={v:x}" for a, v in sorted(writes.items())) or "-"
    return (f"{c['seed']} {c['slot']} {c['x']} {c['y']} {c['map']} {c['notify']} -> {w} "
            f"{','.join(calls) or '-'}")


HEADER = ("# seed slot x y map notify -> writes(addr=byte, final values) calls. The seed draws the whole case "
          "(Lcg of tools/unit_place_check.py, replayed by engine::unit_place)\n")


def run(binary, count, seed0=73000):
    o = Original(binary)
    cases = [random_case(seed0 + 11 * i) for i in range(count)]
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
    kinds = {"linked": 0, "claimed": 0, "outside": 0}
    for line in lines:
        calls = line.rsplit(" ", 1)[1]
        writes = line.split(" -> ")[1].rsplit(" ", 1)[0]
        if calls != "-":
            kinds["linked"] += 1
        elif any(w.split("=")[0].startswith(("74", "75")) for w in writes.split(",")):
            kinds["claimed"] += 1
        else:
            kinds["outside"] += 1
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x569856 unit placement", "cases": a.count, "outcomes": kinds,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
