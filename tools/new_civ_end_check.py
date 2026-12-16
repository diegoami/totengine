#!/usr/bin/env python3
"""Original new-civ initializer 0x488499(civ), slice C (#566): from the end of the start-position
search (0x4896e6) to the return, executed from the unpatched civ2.bak under Unicorn after slices A
(`tools/new_civ_check.py`) and B (`tools/start_position_check.py`) on the same seeded cases.

Slice C replaces the searched position by the leader's preset one at turn 0, fails (a civ that
cannot be placed is removed: its alive bit cleared, its leader word restored, the game over when
fewer than two civs are left) or places the civ: the barbarian units within 8 tiles of the start
are deleted, the first starting unit is created (more after turns 20 and 40 when no human sees the
tile), the civ's palette colour is set and the 21 tiles around the start are shown to it.

Run unchanged: the routine (all three slices), the distance 0x566dad, the bounds test 0x4030f0,
the tile accessor 0x56fff0 and the column wrap 0x566ae2. Replaced callees (recorded; the case
answers where the original's answer is read): the unit deletion 0x56a8c2 (the base harness's stub, `delete:slot`), the unit creation 0x56a1c0,
the unit-type test 0x49ed55 (answered), the palette reads 0x48c7e0 (writes the case's three bytes) and
0x48c820 (answered), the palette write 0x58bc6d, the sweep begin/end 0x571972/0x5719c8 and the tile
reveal 0x5711c9. The slice-B helpers are answered by the position hash of start_position_check. The
vectors hold every byte slice C writes (final values) and the recorded calls; synthetic numbers only.
"""

import argparse
import hashlib
import json
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import new_civ_check as nc  # noqa: E402
import start_position_check as sp  # noqa: E402

STOP_B = sp.STOP_B
MAP_BUFFER = 0x740000
ACTIVE_TILES, CURRENT_CIV, UNIT_COUNT = 0x5DEAA8, 0x67A6E0, 0x607666
PRESET_X, PRESET_Y, OFFSET_X, OFFSET_Y = 0x5D1508, 0x5D1538, 0x5D1620, 0x5D1650
EXTRA_REGIONS = ((0x5F46F0, 0x5F46F8), (0x61FB30, 0x61FB38))
STUBS = {0x56A1C0: (5, 0), 0x49ED55: (3, 0), 0x48C7E0: (4, 16), 0x48C820: (1, 0),
         0x58BC6D: (2, 8), 0x571972: (0, 0), 0x5719C8: (0, 0), 0x5711C9: (6, 0)}


class Original(sp.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE
        for lo, hi in EXTRA_REGIONS:
            self.cpu.hook_add(UC_HOOK_MEM_WRITE, self._write, begin=lo, end=hi - 1)
        for address, (argc, pop) in STUBS.items():
            self.cpu.hook_add(UC_HOOK_CODE, self._record(address, argc, pop), begin=address,
                              end=address)
        self.mark = None
        self.handoff = None
        self.call_mark = 0

    def _stop(self, case):
        if case != STOP_B:
            return super()._stop(case)

        def hook(cpu, _address, _size, _):
            ebp = cpu.reg_read(self.bp)
            local = lambda off: struct.unpack("<i", cpu.mem_read(ebp + off, 4))[0]  # noqa: E731
            self.mark = len(self.writes)
            self.call_mark = len(self.calls)
            self.handoff = (local(-0x44), local(-0x448), local(-0x454), local(-0x460), local(-0x34))
        return hook

    def _record(self, address, argc, pop):
        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            a = struct.unpack(f"<{max(argc, 1)}i", cpu.mem_read(esp + 4, 4 * max(argc, 1)))
            ex = self.ex
            result = 0
            if address == 0x56A1C0:
                self.calls.append(f"unit:{a[0]}:{a[1]}:{a[2]}:{a[3]}:{a[4]}")
            elif address == 0x49ED55:
                self.calls.append(f"can:{a[0]}:{a[1]}:{a[2]}")
                result = ex["can"]
            elif address == 0x48C7E0:
                self.calls.append(f"rgb:{a[0]}")
                for pointer, value in zip(a[1:4], ex["rgb"]):
                    cpu.mem_write(pointer, bytes([value]))
            elif address == 0x48C820:
                self.calls.append(f"shade:{a[0]}")
                result = ex["shade"]
            elif address == 0x58BC6D:
                self.calls.append(f"colour:{cpu.reg_read(self.cx_reg):x}:{a[0]}:{a[1]}")
            elif address == 0x571972:
                self.calls.append("sweep-start")
            elif address == 0x5719C8:
                self.calls.append("sweep-end")
            elif address == 0x5711C9:
                self.calls.append(f"claim:{a[0]}:{a[1]}:{a[2]}:{a[3]}:{a[4]}:{a[5]}")
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook


def end_extras(case):
    """What slice C reads beyond slices A and B: derived from the case seed."""
    g = nc.Lcg(case["seed"] ^ 0x0C0FFEE)
    sx = sp.extras(case)
    turn = case["turn"]
    if g.below(3) == 0:
        d = case["difficulty"]
        turn = (21, 30, 40, 41, 45, 200, 350 - 35 * d, 351 - 35 * d)[g.below(8)]
    width, height = sx["width"], sx["height"]
    preset = [(g.below(width + 6) - 3, g.below(height + 6) - 3) for _ in range(24)]
    offsets = [(g.below(9) - 4, g.below(9) - 4) for _ in range(21)]
    colour = [g.below(40) - 20 for _ in range(21)]
    types = [(g.below(60) + 1, g.below(60) + 1) for _ in range(21)]
    owners = [(0, 0, 0, 1, 2)[g.below(5)] for _ in sx["units"]]
    current = case["civ"] if g.below(2) else g.below(8)
    rgb = [g.below(256) for _ in range(3)]
    return {"turn": turn, "preset": preset, "offsets": offsets, "colour": colour, "types": types,
            "owners": owners, "current": current, "rgb": rgb, "shade": g.below(1000),
            "can": g.below(2), "salt": g.below(256), "g100": g.below(4) == 0,
            "opt2": g.below(2) == 1}


def visibility(index, salt):
    return (index * 37 + salt) & 0xFF


def setup(o, case, ex):
    case["turn"] = ex["turn"]
    sx = sp.extras(case)
    sp.setup(o, case, sx)
    o.w(nc.TURN, ex["turn"], "<h")
    flags = o.r(0x607638, "<H") | (0x100 if ex["g100"] else 0)
    o.w(0x607638, flags, "<H")
    option = o.r(0x607640, "<H")
    o.w(0x607640, (option | 2) if ex["opt2"] else (option & ~2), "<H")
    o.w(CURRENT_CIV, ex["current"], "<i")
    for k, (px, py) in enumerate(ex["preset"]):
        o.w(PRESET_X + 2 * k, px, "<h")
        o.w(PRESET_Y + 2 * k, py, "<h")
    for k, (dx, dy) in enumerate(ex["offsets"]):
        o.w(OFFSET_X + k, dx, "<b")
        o.w(OFFSET_Y + k, dy, "<b")
    for k, v in enumerate(ex["colour"]):
        o.w(0x606F4A + 60 * k, v, "<b")
    for k, (first, second) in enumerate(ex["types"]):
        o.w(0x606F81 + 60 * k, first, "<B")
        o.w(0x606F82 + 60 * k, second, "<B")
    for k, owner in enumerate(ex["owners"]):
        o.w(0x607C58 + 40 * k + 9, owner, "<b")
    o.w(ACTIVE_TILES, MAP_BUFFER, "<I")
    row = (sx["width"] & ~1) // 2
    records = row * sx["height"] + row
    buffer = bytearray(6 * records)
    for index in range(records):
        buffer[6 * index + 4] = visibility(index, ex["salt"])
    o.cpu.mem_write(MAP_BUFFER, bytes(buffer))
    return sx


def run_case(o, case):
    ex = end_extras(case)
    o.ex = ex
    sx = setup(o, case, ex)
    o.case = case
    o.writes, o.notes, o.map_calls = [], [], []
    o.mark = o.handoff = None
    o.call(nc.ROUTINE, case["civ"])
    result = struct.unpack("<i", struct.pack("<I", o.cpu.reg_read(o.ax)))[0]
    out = {"turn": ex["turn"], "result": result, "handoff": o.handoff, "calls": list(o.calls[o.call_mark:]) if o.mark is not None else [],
           "draws": o.draws_used}
    if o.mark is not None:
        after = {}
        for address, size, value in o.writes[o.mark:]:
            for k in range(size):
                after[address + k] = (value >> (8 * k)) & 0xFF
        out["writes"] = after
    return out, sx


def encode(case, out):
    head = f"{case['seed']} {case['civ']} {out['turn']}"
    if out["handoff"] is None:
        return f"{head} skip"
    x, y, attempts, flag, saved = out["handoff"]
    writes = ",".join(f"{a:x}={v:x}" for a, v in sorted(out["writes"].items())) or "-"
    calls = ",".join(out["calls"]) or "-"
    return f"{head} done {out['result']} {x} {y} {attempts} {flag} {saved} {writes} {calls}"


HEADER = ("# seed civ turn skip | done ret x y attempts flag saved-leader writes(addr=byte, slice C only) "
          "calls. Cases derive from the seed (new_civ_check.Lcg, start_position_check.extras, "
          "new_civ_end_check.end_extras).\n")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=2400)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    o = Original(binary)
    lines, ends = [], {}
    for n in range(a.count):
        case = nc.random_case(0x488499 + 7919 * n)
        out, _ = run_case(o, case)
        line = encode(case, out)
        kind = line.split()[3]
        if kind == "done":
            kind = f"ret{line.split()[4]}"
        ends[kind] = ends.get(kind, 0) + 1
        lines.append(line)
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x488499 slice C, 0x4896e6 to the return", "cases": a.count,
              "ends": ends, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
