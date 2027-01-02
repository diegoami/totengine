#!/usr/bin/env python3
"""A person's Go To whose next step is a foreign city: does it stop beside it, or go in and take it?

Executes unpatched civ2.bak under Unicorn on the contexts of tools/treaty_move_check.py, each of them twice from the same memory:

* the plain step: the unit move 0x54c69b(unit, direction, 3), what the number keys call;
* the Go To step 0x4a3369(unit) for a unit with orders 0x0c whose destination is the neighbouring tile, with the
  original finder 0x48e615, the original unit move and everything between them executed unchanged.

The neighbouring tile holds a city of civ 2 or 3 that nobody defends, or one with defenders, or a city of the unit's own civ; the unit is a
person's; the treaty word of the two civs is none, cease-fire, peace, alliance, war and the word's other bits. The incident check
0x53aede answers the case's verdict, and the capture 0x53c765 is recorded as CAPTURE:city:civ:mode and returns. Its own probe is tools/capture_check.py.

A line has the case, what the plain step did and what the Go To did: the result, the recorded calls, the unit's tile, its orders and the movement spent, and
the direction that the Go To step chose. The vectors hold synthetic maps and numbers only.
"""

import argparse
import hashlib
import json
import os
import random
import struct
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import air_units_check as au  # noqa: E402
import airlift_paradrop_check as ap  # noqa: E402
import sea_transport_check as sea  # noqa: E402
import treaty_move_check as tm  # noqa: E402

STEP, GOTO = 0x4A3369, 0x0C
KINDS = ("city-empty", "city-empty", "city-empty", "city-guarded", "own-city")


class Original(tm.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.moves = []
        self.cpu.hook_add(UC_HOOK_CODE, self._moved, begin=sea.MOVE, end=sea.MOVE)

    def _moved(self, cpu, _address, _size, _):
        self.moves.append(struct.unpack("<3i", cpu.mem_read(cpu.reg_read(self.sp) + 4, 12)))


def random_case(rng, index):
    while True:
        case = tm.random_case(rng, index)
        kind, _, rest = case["variant"].partition("-")
        # A Go To keeps its orders: the unit begins with them, and is a person's with movement left.
        if kind == "land" and rest == KINDS[index % len(KINDS)]:
            break
    case["humans"] |= 2
    mover = case["units"][0]
    mover["orders"], mover["spent"] = GOTO, 0
    return case


def play(o, case, by_goto):
    dest = au.setup(o, case)
    o.cpu.mem_write(ap.TREATY, bytes(3348 * 8))
    for (a, b), word in case["treaties"].items():
        o.w(ap.TREATY + 3348 * a + 4 * b, word, "<I")
    o.w(ap.ALIVE_MASK, 0xFF, "<B")
    o.verdict = case["verdict"]
    mover = case["units"][0]
    base = au.UNITS + 40 * mover["slot"]
    o.cpu.mem_write(base + 0x14, struct.pack("<hh", *dest))
    o.moves = []
    if by_goto:
        o.w(sea.ACTIVE, mover["slot"], "<h")
        result = o.call(STEP, mover["slot"])
    else:
        result = o.call(sea.MOVE, mover["slot"], case["direction"], 3)
    state = au.unit_state(o, mover["slot"])  # alive, x, y, orders, spent, damage, counter, moved
    gone = not state[0]
    return {"result": result, "calls": ",".join(o.popups) or "-", "at": None if gone else tuple(state[1:3]),
            "orders": 0 if gone else state[3], "spent": 0 if gone else state[4], "moves": list(o.moves), "draws": o.draws}


def line(case, step, goto):
    mover = case["units"][0]
    dest = (mover["at"][0] + sea.DX[case["direction"]], mover["at"][1] + sea.DY[case["direction"]])
    word = case["treaties"].get((1, case["city_owner"]), 0)
    told = lambda r: f"{r['result']} {r['calls']} {'gone' if not r['at'] else 'in' if r['at'] == dest else 'stays'} {r['orders']:#x} {r['spent']}"
    chosen = ",".join(f"{d}:{flags}" for _, d, flags in goto["moves"]) or "-"
    return f"{case['variant']} {case['city_owner']} {word:#x} {case['verdict']} {mover['type']} {case['direction']} | {told(step)} | {chosen} | {told(goto)}"


HEADER = ("# kind city_owner treaty_word(the mover's of the owner) incident_verdict unit_type direction | the plain step: result calls where orders spent | "
          "the Go To step: direction:flags of its unit moves | result calls where orders spent\n")


def run(binary, count, seed=1034):
    o = Original(binary)
    rng = random.Random(seed)
    lines, seen = [], Counter()
    for i in range(count):
        case = random_case(rng, i)
        step, goto = play(o, case, False), play(o, case, True)
        lines.append(line(case, step, goto))
        same = all(step[k] == goto[k] for k in ("calls", "at", "draws")) and goto["moves"] == step["moves"]
        kind = case["variant"].partition("-")[2]
        what = "capture" if "CAPTURE" in goto["calls"] else "incident" if "INCIDENT" in goto["calls"] else "battle" if "FIGHT" in goto["calls"] else "rest" if "ALLIEDREPAIR" in goto["calls"] else "in" if goto["at"] else "other"
        seen[f"{kind}: {what}, {'as the plain step' if same else 'OTHERWISE'}"] += 1
    return lines, seen


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=1000)
    parser.add_argument("--check", action="store_true", help="compare with the files in docs/evidence")
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines, seen = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(), "cases": len(lines), "outcomes": dict(sorted(seen.items())),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    out = json.dumps(report, indent=2) + "\n"
    if args.check:
        kept = Path(__file__).resolve().parent.parent / "docs" / "evidence"
        assert (kept / "goto-city.json").read_text() == out and (kept / "goto-city-vectors.txt").read_text() == text, "the files differ"
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(out)
    print(json.dumps({k: report[k] for k in ("cases", "outcomes")}, indent=1))


if __name__ == "__main__":
    main()
