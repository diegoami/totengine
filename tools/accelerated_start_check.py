#!/usr/bin/env python3
"""The original's "Accelerated Startup" (slice 4 of the missing choices of a new game): the unpatched civ2.bak's 0x48a428(stage), which
the new game calls once (0x417601) when every civ stands on the map, for the rules of the Original game.

Run unchanged: the routine with all it calls on land, advances, cities, units, squares, ways and rand(). Replaced, and declared in
the report: text buffers, notices, windows and redraws, as in tools/start_balance_check.py, whose cases these are, without
those where two civs start on one square, and a stage of 0 or 1; 0x487ea9 runs first, as in the game. engine::accelerated replays them draw for draw.

  CIVTOT_HOME=... python3 tools/accelerated_start_check.py --report docs/evidence/accelerated-start.json \\
      --vectors docs/evidence/accelerated-start-vectors.txt
"""
import argparse
import collections
import hashlib
import json
import multiprocessing
import os
import struct
from pathlib import Path

import start_balance_check as base
from civ_pass_check import CIV, RULES, STRIDE, UNIT, turn
from palace_waste_check import TILES
from totctl import parse_rules_text

START, CITY, COUNT, SEED0 = 0x48A428, 0x5FD150, 800, 510000
SECOND_KIND = 0x606F82
QUIET = (0x4323AF,)                                     # a new city's name, out of City.txt


def a_case(seed):
    case = base.a_case(seed)
    case["mode"], case["stage"] = 0, seed // 7 % 2
    return case


def real(case):
    """Nobody starts where another stands."""
    places = [u[1:3] for u in case["units"] if u[3]]
    return len(places) == len(set(places))


class Original(base.Original):
    def __init__(self, binary, rules):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary, rules)
        for i in range(21):                             # the second unit of a leader's civ, 3 without @INITIAL_SETTINGS
            self.write(SECOND_KIND + 60 * i, 3 + i % 2, "<B")
        self.data = bytes(self.cpu.mem_read(0x5CC000, 0xC0000))
        for address in QUIET:
            self.cpu.hook_add(UC_HOOK_CODE, lambda *_: self.back(0), begin=address, end=address)
        self.cpu.ctl_flush_tb()


def run(o, case):
    base.put_case(o, case)
    for i in range(len(case["units"])):                 # no orders, and at home nowhere
        o.cpu.mem_write(UNIT + 40 * i + 17, b"\xFF\xFF")
        civ, x, y, live = case["units"][i]
        if live:                                        # the ground is its owner's and taken, as the placement leaves it
            tile = TILES + 6 * (y * case["stored"] + x // 2)
            o.write(tile + 5, civ << 4 | 15, "<B")
            o.write(tile + 1, 1, "<B")
    o.write(0x6705A8, case["seed"] % 64, "<H")          # where the special resources are
    o.write(0x607782, 0, "<B")
    o.write(0x607668, 0, "<h")
    o.write(0x6762F8, 0, "<i")
    o.write(0x6705AE, 0, "<h")
    o.write(0x607648, 0, "<h")
    o.loud, o.granted = True, []
    o.run(base.BALANCE)
    o.run(START, case["stage"])
    o.loud = False
    cities = []
    for i in range(o.read(0x607668, "<h")):
        at = CITY + 92 * i
        cities.append((o.read(at, "<h"), o.read(at + 2, "<h"), o.read(at + 10, "<B"), o.read(at + 11, "<B"),
                       int.from_bytes(o.cpu.mem_read(at + 54, 5), "little")))
    units = []
    for i in range(o.read(0x607666, "<h")):
        at = UNIT + 40 * i
        if o.read(at + 30, "<I"):
            units.append((o.read(at, "<h"), o.read(at + 2, "<h"), o.read(at + 8, "<B"), o.read(at + 9, "<B"),
                          o.read(at + 17, "<B"), o.read(at + 18, "<B")))
    civs = [(o.read(CIV + STRIDE * c + 0x0A, "<i"), o.read(CIV + STRIDE * c + 0x18, "<B"), o.read(CIV + STRIDE * c + 0x1D, "<B"),
             int.from_bytes(o.cpu.mem_read(CIV + STRIDE * c + 96, 13), "little")) for c in range(8)]
    tiles = bytes(o.cpu.mem_read(TILES, 6 * len(case["tiles"])))
    works = [(i, tiles[6 * i + 1] & 0xFE) for i in range(len(case["tiles"])) if tiles[6 * i + 1] & 0xFE]
    seen = 0x811C9DC5                                   # FNV-1a over what each square is known to
    for i in range(len(case["tiles"])):
        seen = (seen ^ tiles[6 * i + 4]) * 0x01000193 & 0xFFFFFFFF
    out = {"case": case, "cities": cities, "units": units, "civs": civs, "works": works, "turn": o.read(0x607648, "<h")}
    rows = lambda r: "+".join(turn.text(x) for x in r) or "-"
    return " ".join([str(case["seed"]), str(case["stage"]), rows(cities), rows(units),
                     "+".join(f"{g},{n},{v},{k:x}" for g, n, v, k in civs), rows(works), str(seen), str(out["turn"]), str(o.read(turn.RAND, "<I"))]), out


def work(job):
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), parse_rules_text(RULES.read_text()))
    return [run(o, case) for case in map(a_case, range(SEED0 + 7 * job[0], SEED0 + 7 * job[1], 7)) if real(case)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    with multiprocessing.Pool() as pool:
        parts = pool.map(work, [(at, min(at + 25, COUNT)) for at in range(0, COUNT, 25)], chunksize=1)
    rows = [row for part in parts for row in part]
    seen = collections.Counter()
    for _, out in rows:
        seen[f"stage {out['case']['stage']}"] += 1
        towns = collections.Counter(c[2] for c in out["cities"])
        seen["second cities"] += sum(n > 1 for n in towns.values())
        seen["larger cities instead"] += sum(c[3] == 7 for c in out["cities"])
        seen["under a monarchy"] += sum(g[2] == 2 for g in out["civs"])
        seen["roads alone"] += sum(w == 16 for _, w in out["works"])
        seen["mines"] += sum(w & 8 != 0 for _, w in out["works"])
        seen["elephants"] += sum(u[2] == 17 for u in out["units"])
    text = ("# seed, stage, cities (x,y,civ,size,buildings), units (x,y,type,civ,orders,home), per civ gold,advances counted,"
            "government,advances known (bits, hex), squares with works (square,works), FNV-1a of who knows each square, turn, rand() state.\n"
            "# The seed draws the case: a_case of tools/start_balance_check.py with game mode 0; the stage is seed / 7 % 2, the resources seed seed % 64.\n"
            + "\n".join(line for line, _ in rows) + "\n")
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()).hexdigest(),
        "rules_sha256": hashlib.sha256(RULES.read_bytes()).hexdigest(),
        "routines": ["0x48a428", "0x487ea9 before it"],
        "command": "python3 tools/accelerated_start_check.py --report docs/evidence/accelerated-start.json "
                   "--vectors docs/evidence/accelerated-start-vectors.txt",
        "replaced": "a new city's name 0x4323af, and what tools/start_balance_check.py replaces",
        "contexts": len(rows), "seen": dict(sorted(seen.items())),
        "not_compared": ["what the new cities build, which the table of units here does not settle"],
        "not_reached": ["the lists of the Science Fiction and Fantasy games (0x607782 = 1, 2)", "a full table of units or cities"],
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("contexts", "seen", "vectors_sha256")}, indent=1))


if __name__ == "__main__":
    main()
