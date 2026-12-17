#!/usr/bin/env python3
"""Original stack integrity check 0x568860(slot) (#566), executed whole from the unpatched civ2.bak
under Unicorn, with its unlink 0x569547 and the placement 0x569856 it uses to repair a cycle.

The check is called by the stack walkers (0x56909a, 0x568fdf) and the unit routines before they
trust a unit's stack links. For a slot it (1) counts the chain along the next links `+0x1c`
(`0x56b64b(slot, 0xb)`): 0x800 or more means a cycle, which is repaired by unlinking
(`0x569547`) and placing again (`0x569856`) every unit from the slot round to the slot; (2) walks the
previous links `+0x1a` and the next links from the slot, cutting a link whose far end is dead (id word
`+0x1e` is 0) or stands on another tile (words `+0`, `+2`, `+4`), and clears the far end's back link when
it points at the unit; every cut is logged (`0x58fa59(text, slot)`) and makes the answer 0. A busy flag
`[0x65be78]` ends it with 1 at once; a slot outside 0..0x801 raises the fatal box `0x59769b` (recorded).

Run unchanged: the routine, `0x56b64b`, `0x569547`, `0x569856` with `0x569113`/`0x56909a` (so a repair
calls the check again), `0x4030f0`, `0x56fff0`. Recorded: the log `0x58fa59` (`log:text:slot`, the text
is the address). Not run: the network branches (`[0x607652] >= 3`). One map. The seeds are
generated cases with consistent stacks and then damage (dead links, other tile, one-sided links, cycles);
a seed that does not finish (a cycle of previous links never ends) is left out. The vectors hold synthetic
numbers only.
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

ROUTINE = 0x568860
UNITS, UNIT_STRIDE, UNIT_COUNT = 0x607C58, 40, 0x607666
NET, BUSY = 0x607652, 0x65BE78
ACTIVE_PTR = 0x5DEAA8
BUFFER = 0x740000
REGIONS = ((0x5C0000, 0x6B0000), (0x740000, 0x760000))
LOGS = {0x5DE68C: "cycle", 0x5DE6B8: "prev-dead", 0x5DE6E8: "next-dead",
        0x5DE718: "prev-tile", 0x5DE750: "next-tile"}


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
    return [g.below(256), flags, g.below(256), g.below(256), g.below(256), g.below(256)]


def random_case(seed):
    g = Lcg(seed)
    width = 2 * (3 + g.below(4))
    height = 3 + g.below(4)
    busy = 1 if g.below(10) == 0 else 0
    tiles = [tile_record(g) for _ in range(width // 2 * height + width // 2 + 2)]
    count = 2 + g.below(10)
    units = []
    for _ in range(count):
        x = g.below(min(width, 4))
        y = g.below(min(height, 3))
        owner = g.below(10)
        live = g.below(6) != 0
        units.append({"x": x, "y": y, "owner": owner, "live": live})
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
    for _ in range(1 + g.below(4)):
        kind = g.below(5)
        i = g.below(count)
        if kind == 0:
            units[i]["live"] = False
        elif kind == 1:
            units[i]["x"] = (units[i]["x"] + 1) % width
        elif kind == 2:
            units[i]["next"] = g.below(count + 1) - 1
        elif kind == 3:
            units[i]["prev"] = g.below(count + 1) - 1
        else:
            t = i
            for _ in range(count):
                if units[t]["next"] < 0:
                    break
                t = units[t]["next"]
            units[t]["next"] = i
    slot = g.below(count)
    return {"seed": seed, "w": width, "h": height, "busy": busy, "slot": slot, "units": units,
            "tiles": tiles}


class Original(sc.Original):
    FIRST_STOP = 3

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
        self.writes = []
        for lo, hi in REGIONS:
            self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=lo, end=hi - 1)
        for address, pop in ((0x58FA59, 0), (0x59769B, 16)):
            self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, pop), begin=address, end=address)

    def _write(self, _cpu, _access, address, size, value, _user):
        self.writes.append((address, size, value & ((1 << (8 * size)) - 1)))

    def _stub(self, address, pop):
        if address == ROUTINE:
            return lambda *_: None  # run the real routine
        if address not in (0x58FA59, 0x59769B):
            return super()._stub(address, pop)

        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            if address == 0x58FA59:
                text, slot = struct.unpack("<Ii", cpu.mem_read(esp + 4, 8))
                self.calls.append(f"log:{LOGS.get(text, hex(text))}:{slot}")
            else:
                self.calls.append("fatal")
            cpu.reg_write(self.ax, 0)
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, struct.unpack("<I", cpu.mem_read(esp, 4))[0])
        return hook

    def setup(self, c):
        self.reset()
        self.w(NET, 0, "<B")
        self.w(BUSY, c["busy"], "<I")
        self.w(sc.CUR_MAP, 0, "<i")
        self.w(sc.MAP_W, c["w"], "<h")
        self.w(0x6705A2, c["h"], "<h")
        self.w(UNIT_COUNT, len(c["units"]), "<h")
        table = bytearray(UNIT_STRIDE * len(c["units"]))
        for i, u in enumerate(c["units"]):
            base = UNIT_STRIDE * i
            struct.pack_into("<HHH", table, base, u["x"], u["y"], 0)
            table[base + 9] = u["owner"]
            struct.pack_into("<HH", table, base + 0x1A, u["prev"] & 0xFFFF, u["next"] & 0xFFFF)
            if u["live"]:
                struct.pack_into("<I", table, base + 0x1E, 1000 + i)
        self.cpu.mem_write(UNITS, bytes(table))
        self.w(ACTIVE_PTR, BUFFER, "<I")
        self.cpu.mem_write(BUFFER, b"".join(bytes(t) for t in c["tiles"]))

    def run_case(self, c):
        self.setup(c)
        self.writes = []
        self.case = c
        self.call(ROUTINE, c["slot"])
        answer = self.cpu.reg_read(self.ax) & 0xFFFFFFFF
        final = {}
        for address, size, value in self.writes:
            for k in range(size):
                final[address + k] = (value >> (8 * k)) & 0xFF
        return answer, final, list(self.calls)


def encode(c, out):
    answer, writes, calls = out
    w = ",".join(f"{a:x}={v:x}" for a, v in sorted(writes.items())) or "-"
    return f"{c['seed']} {c['slot']} -> {answer} {w} {' '.join(calls) or '-'}"


HEADER = ("# seed slot -> answer writes(addr=byte, final values) calls. The seed draws the whole case "
          "(Lcg of tools/stack_check_check.py, replayed by engine::stack_integrity)\n")


def run(binary, count, seed0=57000):
    o = Original(binary)
    cases, lines = [], []
    seed = seed0
    while len(lines) < count:
        c = random_case(seed)
        seed += 7
        try:
            out = o.run_case(c)
        except AssertionError:
            continue  # a cycle of previous links never ends
        cases.append(c)
        lines.append(encode(c, out))
    return cases, lines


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
    stats = {"clean": 0, "repaired": 0, "busy": 0}
    logs = {}
    for line, c in zip(lines, cases):
        calls = line.split(" -> ")[1].split(" ", 2)
        if c["busy"]:
            stats["busy"] += 1
        elif len(calls) < 3 or calls[2] == "-":
            stats["clean"] += 1
        else:
            stats["repaired"] += 1
            for call in calls[2].split(" "):
                logs[call.split(":")[1]] = logs.get(call.split(":")[1], 0) + 1
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x568860 stack integrity check", "cases": a.count, "outcomes": stats,
              "logs": logs, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
