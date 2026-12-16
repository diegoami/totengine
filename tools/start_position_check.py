#!/usr/bin/env python3
"""Original new-civ initializer 0x488499(civ), slice B (#566): the start-position search, from
0x489235 (the civ's alive test) to 0x4896e6, run after slice A (`tools/new_civ_check.py`) on the
same seeded cases, executed from the unpatched civ2.bak under Unicorn.

The search draws up to thousands of random positions (`rand()` for x, then y) and takes the first
that passes a ladder of tests which relax with the number of attempts: not ocean, a tile quality
`0x5703be`, the distance to the nearest city or, at turn 0, unit (`0x42fffc`, `0x566dad`), the
landmass word table `0x61bcaa`, the other civs' city counts on the landmass (after turn 200) and
three site tests `0x57093f`, `0x570599` and `0x5706e4`.

Run unchanged: the routine, slice A and the distance `0x566dad`. Replaced callees, answered by a
pure hash of the position (the Rust replay computes the same hash; each is its own later slice):
the map selector `0x56e2c3` (recorded), the tile quality `0x5703be`, the landmass `0x5701d1`, the
ocean test `0x57012c`, the site tests `0x57093f`/`0x570599`/`0x5706e4` and the nearest-city search
`0x42fffc` (index and the distance it leaves in `0x5e6f70`). The vectors hold synthetic numbers only.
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
import steal_tech_check as sc  # noqa: E402

STOP_B = 0x4896E6
DIST = 0x5E6F70
LANDMASS_WORDS = 0x61BCAA
HELPERS = {0x56E2C3: 3, 0x5703BE: 2, 0x5701D1: 3, 0x57012C: 3, 0x57093F: 3, 0x570599: 3,
           0x5706E4: 3, 0x42FFFC: 5}
BEYOND = nc.REGIONS + ((0x5E6F70, 0x5E6F74), (0x61BC00, 0x61BE00), (0x607660, 0x607670))


def h(x, y, salt):
    """The position hash both this probe and the Rust replay use."""
    v = (x * 73856093) ^ (y * 19349663) ^ (salt * 83492791)
    v &= 0xFFFFFFFF
    v ^= v >> 13
    v = (v * 1274126177) & 0xFFFFFFFF
    return v >> 8


class Original(nc.Original):
    STOP_AT_SEARCH = False

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._stop(STOP_B), begin=STOP_B, end=STOP_B)
        for address, count in HELPERS.items():
            self.cpu.hook_add(UC_HOOK_CODE, self._helper(address, count), begin=address, end=address)

    def _helper(self, address, count):
        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack(f"<{count}i", cpu.mem_read(esp + 4, 4 * count))
            x, y = args[0], args[1]
            result = 0
            if address == 0x56E2C3:
                self.map_calls.append(args[0])
            elif address == 0x5703BE:
                result = h(x, y, 1) % 21
            elif address == 0x5701D1:
                result = h(x, y, 2) % 9
            elif address == 0x57012C:
                result = int(h(x, y, 3) % 100 < 25)
            elif address == 0x57093F:
                result = int(h(x, y, 4) % 100 < 30)
            elif address == 0x570599:
                result = h(x, y, 5) % 5 - 2
            elif address == 0x5706E4:
                result = int(h(x, y, 6) % 100 < 20)
            elif address == 0x42FFFC:
                if h(x, y, 7) % 4 == 0:
                    result = -1
                else:
                    result = h(x, y, 8) % 5
                    self.w(DIST, h(x, y, 9) % 25, "<i")
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            cpu.reg_write(self.sp, esp + 4)
            cpu.reg_write(self.ip, ret)
        return hook


def extras(case):
    """The inputs slice B reads beyond slice A's: derived from the case seed."""
    g = nc.Lcg(case["seed"] ^ 0x5A5A5A5A)
    flat = g.below(2) == 1
    width = (20, 40, 60, 90, 120)[g.below(5)]
    height = (16, 20, 30, 50, 70)[g.below(5)]
    units = []
    for _ in range(g.below(13)):
        units.append({"id": g.below(3) and 100 + len(units), "map": (0, 0, 0, 1)[g.below(4)],
                      "x": g.below(width), "y": g.below(height)})
    words = [g.below(41) for _ in range(9)]
    sums = [[(0, 0, 0, 1 + g.below(4))[g.below(4)] for _ in range(9)] for _ in range(8)]
    leader_bytes = [g.below(5) for _ in range(21)]
    leader_id = g.below(21)
    return {"flat": flat, "width": width, "height": height, "units": units, "words": words,
            "sums": sums, "leader_bytes": leader_bytes, "leader_id": leader_id}


def setup(o, case, ex):
    nc.setup(o, case)
    o.w(0x607638, 0x8000 if ex["flat"] else 0, "<H")
    o.w(0x6705A0, ex["width"], "<h")
    o.w(0x6705A2, ex["height"], "<h")
    o.w(0x6762F8, 0, "<i")
    o.w(0x607666, len(ex["units"]), "<h")
    for k, u in enumerate(ex["units"]):
        base = 0x607C58 + 40 * k
        o.w(base, u["x"], "<h")
        o.w(base + 2, u["y"], "<h")
        o.w(base + 4, u["map"], "<h")
        o.w(base + 0x1E, u["id"], "<I")
    for k, w in enumerate(ex["words"]):
        o.w(LANDMASS_WORDS + 40 * k, w, "<h")
    for civ in range(1, 8):
        for lm in range(9):
            o.w(0x5F6E70 + civ * nc.STRIDE + lm, ex["sums"][civ][lm], "<B")
    for k, v in enumerate(ex["leader_bytes"]):
        o.w(nc.LEADERS + 60 * k + 0x35, v, "<B")
    # A human civ (turn 0) keeps the leader id the record held.
    o.w(0x5F68AE + case["civ"] * nc.STRIDE, ex["leader_id"], "<h")


def run_case(o, case):
    ex = extras(case)
    setup(o, case, ex)
    o.case = case
    o.writes, o.notes, o.map_calls = [], [], []
    o.call(nc.ROUTINE, case["civ"])
    ebp = o.cpu.reg_read(o.bp)
    local = lambda off: struct.unpack("<i", o.cpu.mem_read(ebp + off, 4))[0]  # noqa: E731
    stopped_b = o.stopped == STOP_B
    return {"stopped": o.stopped, "stop_b": stopped_b, "draws": o.draws_used,
            "result": struct.unpack("<i", struct.pack("<I", o.cpu.reg_read(o.ax)))[0],
            "x": local(-0x44) if stopped_b else 0, "y": local(-0x448) if stopped_b else 0,
            "attempts": local(-0x454) if stopped_b else 0,
            "dist": o.r(DIST, "<i") if stopped_b else 0, "map_calls": list(o.map_calls),
            "flag": o.r(0x65BE50, "<I")}


def encode(case, r):
    ex = extras(case)
    end = "search" if r["stop_b"] else "return"
    return (f"{case['seed']} {case['civ']} {case['turn']} {end} {r['result']} {r['draws']} "
            f"{r['x']} {r['y']} {r['attempts']} {r['dist']} {r['flag']} "
            f"{','.join(map(str, r['map_calls'])) or '-'}")


HEADER = ("# seed civ turn end(search = accepted at 0x4896e6 | return) result draws x y attempts dist "
          "0x65be50 map-selector-calls. Cases derive from the seed (new_civ_check.Lcg + extras()).\n")


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=1200)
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
        r = run_case(o, case)
        line = encode(case, r)
        ends[line.split()[3]] = ends.get(line.split()[3], 0) + 1
        lines.append(line)
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x488499 start-position search 0x489235..0x4896e6", "cases": a.count,
              "ends": ends, "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "declaration"}))


if __name__ == "__main__":
    main()
