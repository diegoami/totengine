#!/usr/bin/env python3
"""Original capture dispatcher 0x53c765(city, captor, mode), its fifth part (#566): the captured city's
production and the captor's view of it, from 0x53e8b5 to 0x53ed5f, executed from the unpatched civ2.bak
under Unicorn.

Entered at 0x53e8b5 with a fabricated frame (`tools/capture_effects_check.py`; the city is not -1 here: a
destroyed city jumped past this part). It reads the arguments city and captor, the locals victim `[ebp-0x80]`,
column `[ebp-0x720]` and row `[ebp-0x72c]`. For a **human captor**: with either civ's government byte
`0x5f68bd` at least 5 and a non-zero difficulty `0x607658`, the city gets flag `0x1`; the production is kept
when the captor can build it (`0x49ed55` for a unit, `0x49f381` for an improvement or wonder), else it becomes
the best buildable unit type (types 0x50 down to 0 by `+0x0d / +0x10`, plus one with flag `0x4` in byte
`+5`; only types whose byte `+0x12` is 1 when option `0x607782` is 0), the 8 tiles around the city are shown
to the captor and the city window is opened. For any other captor the production becomes 0 (5 for the
barbarians, or the type of the first unit on the tile `0x5691ed`), the captor's per-type count `0x5f6a20`
of it rises and the computer's rebuild `0x434d81(city, 99)` is called. Run unchanged: the part, `0x4030f0`,
`0x566ae2`, `0x56fff0`. Replaced (recorded): the can-build tests (the case), `0x467d9d`, `0x467d19`, `0x4f004f`,
`0x4eabed` (`window:city`), `0x4f00ab`, `0x5691ed` (the case), the sweep helpers and `0x434d81`. The global
`0x5d75a8` the window bracket sets and clears is not modelled. The vectors hold synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import capture_effects_check as ce  # noqa: E402
import steal_tech_check as sc  # noqa: E402

ENTRY, STOP = 0x53E8B5, 0x53ED5F
Lcg = ce.Lcg
TYPES, UNITS = 0x5F4700, 0x607C58
OFFSET_X, OFFSET_Y = 0x5D1600, 0x5D1610
GOV, DIFFICULTY, OPTION = 0x5F68BD, 0x607658, 0x607782
TYPE_COUNT = 0x51
EXTRA_CDECL = (0x49ED55, 0x49F381, 0x467D9D, 0x5691ED, 0x434D81)
EXTRA_THIS = {0x4F004F: 0, 0x4F00AB: 0}


def random_case(seed):
    g = Lcg(seed)
    width = 2 * (3 + g.below(3))
    height = 4 + g.below(3)
    flat = g.below(4) == 0
    victim = 1 + g.below(7)
    captor = g.below(8)
    if captor == victim:
        captor = (captor + 1) % 8
    if g.below(6) == 0:
        captor = 0
    kind = g.below(4)
    humans = (1 << captor) if kind == 0 else (g.below(256) & ~(1 << captor) if kind == 1 else g.below(256))
    gov = [g.below(7) for _ in range(8)]
    difficulty = g.below(6)
    option = g.below(2)
    x = g.below(width)
    y = g.below(height)
    prod = (g.below(0x51) if g.below(2) else -(2 + g.below(0x2E)))
    flags = g.below(256)
    can_unit = [g.below(2) != 0 for _ in range(TYPE_COUNT)]
    can_impr = [g.below(2) != 0 for _ in range(0x40)]
    types = []
    for _ in range(TYPE_COUNT):
        a = g.below(60)
        b = (1 + g.below(5)) * (1 if g.below(8) else -1)
        flag5 = g.below(256)
        domain = g.below(3)
        types.append((a, b, flag5, domain))
    nunit = 1 + g.below(5)
    unit_types = [g.below(0x51) for _ in range(nunit)]
    first_unit = (g.below(nunit) if g.below(3) else -1)
    ptypes = [g.below(4) for _ in range(TYPE_COUNT)]
    offsets = [(g.below(5) - 2, g.below(5) - 2) for _ in range(8)]
    count = (width // 2) * height + width // 2 + 2
    records = [[g.below(256), g.below(256), g.below(256), g.below(4), g.below(256), g.below(256)]
               for _ in range(count)]
    return {"seed": seed, "w": width, "h": height, "flat": flat, "victim": victim, "captor": captor,
            "humans": humans, "gov": gov, "difficulty": difficulty, "option": option, "x": x, "y": y,
            "prod": prod, "flags": flags, "can_unit": can_unit, "can_impr": can_impr, "types": types,
            "unit_types": unit_types, "first_unit": first_unit, "ptypes": ptypes, "offsets": offsets,
            "records": records, "mode": 0}


class Original(ce.Original):
    ENTRY, STOP, ALT_STOPS = ENTRY, STOP, ()
    THISCALL = {**ce.THISCALL, **EXTRA_THIS}

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address in EXTRA_CDECL:
            if address not in sc.CDECL:
                self.cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)

    def _stub(self, address, pop):
        if address not in EXTRA_CDECL and address not in EXTRA_THIS:
            return super()._stub(address, pop)

        def hook(cpu, _a, _s, _u):
            esp = cpu.reg_read(self.sp)
            a = struct.unpack("<4i", cpu.mem_read(esp + 4, 16))
            c = self.case
            result = 0
            if address == 0x49ED55:
                result = int(c["can_unit"][a[2]]) if 0 <= a[2] < TYPE_COUNT else 0
            elif address == 0x49F381:
                result = int(c["can_impr"][a[2]]) if 0 <= a[2] < 0x40 else 0
            elif address == 0x467D9D:
                self.calls.append("ui:467d9d")
            elif address == 0x5691ED:
                self.calls.append(f"unit_at:{a[0]}:{a[1]}:{a[2]}")
                result = c["first_unit"]
            elif address == 0x434D81:
                self.calls.append(f"rebuild:{a[0]}:{a[1]}")
            elif address == 0x4F004F:
                self.calls.append("ui:4f004f")
            elif address == 0x4F00AB:
                self.calls.append("ui:4f00ab")
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def setup(self, c):
        self.reset()
        self.w(sc.CUR_MAP, 0, "<i")
        self.w(sc.MAP_W, c["w"], "<h")
        self.w(0x6705A2, c["h"], "<h")
        self.w(sc.GAME_FLAGS, 0x8000 if c["flat"] else 0, "<H")
        self.w(ce.HUMANS, c["humans"], "<B")
        self.w(DIFFICULTY, c["difficulty"], "<B")
        self.w(OPTION, c["option"], "<B")
        for civ in range(8):
            self.w(GOV + civ * ce.CIV, c["gov"][civ], "<B")
            self.cpu.mem_write(0x5F6A20 + civ * ce.CIV, bytes(c["ptypes"]))
        for t, (a, b, flag5, domain) in enumerate(c["types"]):
            self.w(TYPES + 40 * t + 0x0D, a, "<b")
            self.w(TYPES + 40 * t + 0x10, b, "<b")
            self.w(TYPES + 40 * t + 0x05, flag5, "<B")
            self.w(TYPES + 40 * t + 0x12, domain, "<b")
        for i, (dx, dy) in enumerate(c["offsets"]):
            self.w(OFFSET_X + i, dx, "<b")
            self.w(OFFSET_Y + i, dy, "<b")
        self.cpu.mem_write(ce.CITIES, bytes(ce.CITY * 16))
        rec = bytearray(ce.CITY)
        struct.pack_into("<hhh", rec, 0, c["x"], c["y"], 0)
        struct.pack_into("<I", rec, 6, c["flags"])
        rec[0x0A] = c["victim"]
        rec[0x3B] = c["prod"] & 0xFF
        struct.pack_into("<I", rec, 0x56, 1000)
        self.cpu.mem_write(ce.CITIES, bytes(rec))
        self.w(ce.CITY_COUNT, 1, "<h")
        table = bytearray(40 * len(c["unit_types"]))
        for i, t in enumerate(c["unit_types"]):
            table[40 * i + 8] = t
        self.cpu.mem_write(UNITS, bytes(table))
        self.w(ce.ACTIVE_PTR, ce.BUFFER, "<I")
        self.cpu.mem_write(ce.BUFFER, b"".join(bytes(r) for r in c["records"]))

    def run_case(self, c):
        self.setup(c)
        self.writes = []
        self.case = c
        self.calls = []
        self.stopped = None
        self.cpu.mem_write(ce.FRAME, struct.pack("<I", sc.SENTINEL))
        frame = {0x08: 0, 0x0C: c["captor"], 0x10: c["mode"], -0x80: c["victim"], -0x720: c["x"],
                 -0x72C: c["y"]}
        for off, v in frame.items():
            self.cpu.mem_write(ce.FRAME + off, struct.pack("<i", v))
        self.cpu.reg_write(self.bp, ce.FRAME)
        self.cpu.reg_write(self.sp, ce.FRAME - 0x780)
        self.cpu.emu_start(ENTRY, sc.SENTINEL, count=3_000_000)
        assert self.stopped == STOP, f"seed {c['seed']} stopped at {self.cpu.reg_read(self.ip):#x}"
        final = {}
        for address, size, value in self.writes:
            for k in range(size):
                final[address + k] = (value >> (8 * k)) & 0xFF
        return final, list(self.calls)


def encode(c, out):
    writes, calls = out
    w = ",".join(f"{a:x}={v:x}" for a, v in sorted(writes.items())) or "-"
    return f"{c['seed']} -> {w} {','.join(calls) or '-'}"


HEADER = ("# seed -> writes(addr=byte, final values) calls. The seed draws the whole case (Lcg of "
          "tools/capture_production_check.py, replayed by engine::capture_production); entry at 0x53e8b5 with a "
          "fabricated frame, stop at 0x53ed5f\n")


def run(binary, count, seed0=97000):
    o = Original(binary)
    cases = [random_case(seed0 + 29 * i) for i in range(count)]
    outs = [o.run_case(c) for c in cases]
    return cases, [encode(c, out) for c, out in zip(cases, outs)], outs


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
    cases, lines, outs = run(binary, a.count)
    text = HEADER + "\n".join(lines) + "\n"
    kinds = {"human_captor": 0, "flag_set": 0, "production_kept": 0, "production_searched": 0,
             "tiles_shown": 0, "computer_captor": 0, "barbarian_captor": 0, "unit_on_tile": 0}
    for c, (writes, calls) in zip(cases, outs):
        human = c["humans"] >> c["captor"] & 1
        kinds["human_captor"] += human
        kinds["computer_captor"] += not human
        kinds["barbarian_captor"] += (not human) and c["captor"] == 0
        kinds["flag_set"] += human and (ce.CITIES + 6) in writes
        kinds["production_searched"] += human and (ce.CITIES + 0x3B) in writes
        kinds["production_kept"] += human and (ce.CITIES + 0x3B) not in writes
        kinds["tiles_shown"] += any(x.startswith("reveal:") for x in calls)
        kinds["unit_on_tile"] += any(x.startswith("unit_at:") for x in calls) and c["first_unit"] >= 0
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x53c765 fifth part, 0x53e8b5 to 0x53ed5f", "cases": a.count,
              "outcomes": kinds, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
