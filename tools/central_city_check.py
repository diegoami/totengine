#!/usr/bin/env python3
"""Original central-city search 0x53b6ba(civ) and city transfer 0x53b87a(city, from, to) (#566),
two helpers of the civil war and the capture dispatcher, executed from the unpatched civ2.bak
under Unicorn.

* ``central`` - 0x53b6ba: the civ's city on the active map whose summed distance (0x566dad) to
  all the civ's cities (itself counts 0) is the smallest; a tie keeps the lower slot; -1 when the
  civ has none. The dispatcher uses it to put the Palace back after a civil war.
* ``transfer`` - 0x53b87a: the city count words and the population words (civ + 0x5f6910 and
  0x5f6914) of both civs follow the city's size byte, the city's owner byte changes and the
  tile claims are refreshed (0x57145c, recorded).

Run unchanged: both routines and the distance 0x566dad (with the map width and flat-map flag).
Replaced callee (recorded): the tile claim refresh 0x57145c. The vectors hold synthetic numbers
only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import steal_tech_check as sc  # noqa: E402

CENTRAL, TRANSFER, CLAIM = 0x53B6BA, 0x53B87A, 0x57145C
CITIES, CITY_COUNT, CUR_MAP, MAP_W = sc.CITIES, sc.CITY_COUNT, sc.CUR_MAP, sc.MAP_W
CIV_CITIES, CIV_STRIDE = 0x5F6910, sc.CIV_STRIDE
POP = 0x5F6914
SLOTS = 12


class Original(sc.Original):
    FIRST_STOP = 3

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.cpu.hook_add(UC_HOOK_CODE, self._claim, begin=CLAIM, end=CLAIM)

    def _claim(self, cpu, _address, _size, _):
        esp = cpu.reg_read(self.sp)
        args = struct.unpack("<5i", cpu.mem_read(esp + 4, 20))
        self.calls.append("claim:" + ":".join(map(str, args)))
        ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
        cpu.reg_write(self.ax, 0)
        cpu.reg_write(self.sp, esp + 4)
        cpu.reg_write(self.ip, ret)


def random_case(rng, kind):
    civs = rng.sample(range(1, 8), 3)
    cities = []
    for _ in range(rng.randrange(0, SLOTS + 1)):
        cities.append({"x": rng.randrange(0, 40, 2) + len(cities) % 2, "y": rng.randrange(0, 30),
                       "owner": rng.choice(civs), "size": rng.choice((1, 3, 8, 12, 16, 30, 127, 200)),
                       "live": rng.random() < 0.9, "map": rng.choice((0, 0, 0, 0, 1))})
    return {"kind": kind, "civ": civs[0], "civs": civs, "cities": cities, "width": rng.choice((40, 50)),
            "flat": rng.random() < 0.3,
            "counts": [rng.choice((0, 3, 9, 100)) for _ in range(8)],
            "pops": [rng.choice((0, 5, 40, 300, 30000, -5)) for _ in range(8)],
            "city": rng.randrange(max(1, len(cities))), "to": rng.choice(civs[1:])}


def setup(o, case):
    o.reset()
    o.w(CUR_MAP, 0, "<i")
    o.w(MAP_W, case["width"], "<h")
    o.w(sc.GAME_FLAGS, 0x8000 if case["flat"] else 0, "<H")
    for civ in range(8):
        o.w(CIV_CITIES + civ * CIV_STRIDE, case["counts"][civ], "<h")
        o.w(POP + civ * CIV_STRIDE, case["pops"][civ], "<h")
    o.cpu.mem_write(CITIES, bytes(92 * SLOTS))
    for slot, c in enumerate(case["cities"]):
        rec = bytearray(92)
        struct.pack_into("<hhh", rec, 0, c["x"], c["y"], c["map"])
        rec[0x0A], rec[0x0B] = c["owner"], c["size"]
        struct.pack_into("<I", rec, 0x56, 1000 + slot if c["live"] else 0)
        o.cpu.mem_write(CITIES + 92 * slot, bytes(rec))
    o.w(CITY_COUNT, len(case["cities"]), "<h")


def run_case(o, case):
    setup(o, case)
    o.case = case
    if case["kind"] == "central":
        o.call(CENTRAL, case["civ"])
        result = struct.unpack("<i", struct.pack("<I", o.cpu.reg_read(o.ax)))[0]
        return {"result": result, "calls": list(o.calls)}
    o.call(TRANSFER, case["city"], case["civ"], case["to"])
    return {"result": 0, "calls": list(o.calls),
            "counts": [o.r(CIV_CITIES + civ * CIV_STRIDE, "<h") for civ in range(8)],
            "pops": [o.r(POP + civ * CIV_STRIDE, "<h") for civ in range(8)],
            "owner": o.r(CITIES + 92 * case["city"] + 0x0A, "<B")}


def joined(values):
    return "+".join(map(str, values)) or "-"


def encode(case, out):
    cities = joined(f"{c['x']}:{c['y']}:{c['owner']}:{c['size']}:{int(c['live'])}:{c['map']}"
                    for c in case["cities"])
    head = (f"{case['kind']} {case['civ']} {case['width']} {int(case['flat'])} {cities} "
            f"{joined(case['counts'])} {joined(case['pops'])} {case['city']} {case['to']} ->")
    if case["kind"] == "central":
        return f"{head} {out['result']}"
    return (f"{head} {joined(out['counts'])} {joined(out['pops'])} {out['owner']} "
            f"{joined(out['calls'])}")


HEADER = ("# kind civ width flat cities(x:y:owner:size:live:map) counts(civ 0..7, word 0x5f6910) "
          "pops(word 0x5f6914) city to -> central: slot | transfer: counts pops owner calls\n")


def run(binary, count, seed=53686):
    o = Original(binary)
    rng = random.Random(seed)
    return [encode(c, run_case(o, c)) for c in
            (random_case(rng, "central" if i % 2 == 0 else "transfer") for i in range(count))]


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
    lines = run(binary, a.count)
    text = HEADER + "\n".join(lines) + "\n"
    report = {"source": "civ2.bak", "source_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x53b6ba (central city) and 0x53b87a (city transfer)", "cases": a.count,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report))


if __name__ == "__main__":
    main()
