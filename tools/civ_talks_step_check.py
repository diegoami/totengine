#!/usr/bin/env python3
"""A computer civ's unit steps onto other civs' units and cities under every treaty (row 21 of
docs/codex-goal.md): the unpatched civ2.bak's unit move 0x54c69b(unit, direction, 3) on the contexts of
tools/treaty_move_check.py, with the mover's civ never a person's and with lone Diplomats among those it meets.

What it shows, by the mover's word of the other civ:

* a city of an ally: a rest, no move; an ally's units in the open: no battle, a move is spent;
* a lone Diplomat of a civ with a cease-fire or peace, standing nearer to a city of the mover's civ than to
  any other: sent to its largest city (the Palace counts 50); the mover stays, unspent;
* an empty city under any treaty: the unit stops, its orders end, no movement is spent;
* any other units: the battle, which calls MAKEAGGRESSION (the run stops there).

  CIVTOT_HOME=... python3 tools/civ_talks_step_check.py --report docs/evidence/civ-talks-step.json \\
      --vectors docs/evidence/civ-talks-step-vectors.txt
"""
import argparse
import hashlib
import json
import multiprocessing
import os
import random
from pathlib import Path

import air_units_check as au
import airlift_paradrop_check as ap
import sea_transport_check as sea
import treaty_move_check as tm

DIPLOMAT, ROLE = 24, 6
au.UNIT_TYPES[DIPLOMAT] = (0, 2, 0, 0, 1, 1, 1, 0, 0)
FIRST, CASES = 3, 1500


def random_case(rng, index):
    lone = rng.random() < 0.65
    while True:
        case = tm.random_case(rng, index)
        land = case["variant"].startswith("land")
        if not lone or land and case["variant"] in ("land-stack", "land-city-guarded"):
            break
    case["humans"] &= ~2
    mover, dest = case["units"][0], None
    d = case["direction"]
    dest = (mover["at"][0] + sea.DX[d], mover["at"][1] + sea.DY[d])
    others = [u for u in case["units"] if u["at"] == dest]
    if lone and others:
        others[0]["type"] = DIPLOMAT
        for u in others[1:]:
            if rng.random() < 0.8:
                case["units"].remove(u)
                case["placement"].remove(u["slot"])
    if lone and rng.random() < 0.7:
        a, b = next(k for k in case["treaties"] if k[0] == 1)
        case["treaties"][a, b] = rng.choice((2, 4, 5, 5, 0xD, 0x405))
    # Cities of both, away from the two tiles.
    case["towns"] = []
    taken = {mover["at"], dest}
    for owner in rng.sample((1, 1, 2, 2, 3), rng.randrange(6)):
        x, y = rng.randrange(20), rng.randrange(20)
        x -= (x + y) % 2
        if x >= 0 and (x, y) not in taken and max(abs(x - dest[0]), abs(y - dest[1])) > 1 \
                and max(abs(x - mover["at"][0]), abs(y - mover["at"][1])) > 1:
            taken.add((x, y))
            case["towns"].append((x, y, owner, rng.choice((1, 3, 3, 8, 20)), int(rng.random() < 0.25)))
    return case


def run_case(o, case):
    a, b = next(k for k in case["treaties"] if k[0] == 1)
    setup = au.setup

    def with_towns(o, case):
        dest = setup(o, case)
        o.w(au.TYPES + 40 * DIPLOMAT + 0x12, ROLE, "<B")
        for i, (x, y, owner, size, palace) in enumerate(case["towns"]):
            rec = bytearray(92)
            rec[0:4] = x.to_bytes(2, "little") + y.to_bytes(2, "little")
            rec[0x0A], rec[0x0B], rec[0x36] = owner, size, palace << 1
            rec[0x56] = 77 + i
            o.cpu.mem_write(sea.CITIES + 92 * (FIRST + i), bytes(rec))
            at = sea.TILE_BASE + sea.stored(x, y) * 6
            o.w(at, 1, "<B")
            o.w(at + 1, 2, "<B")
            o.w(at + 5, owner << 4, "<B")
        return dest
    au.setup = with_towns
    try:
        line = tm.run_case(o, case)
    finally:
        au.setup = setup
    words = ",".join(f"{o.r(ap.TREATY + 3348 * x + 4 * y, '<I'):x}" for x, y in ((a, b), (b, a)))
    towns = "+".join(",".join(map(str, t)) for t in case["towns"]) or "-"
    return f"{line} | {b} {towns} {words}"


def work(job):
    first, last = job
    o = tm.Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes())
    lines = []
    for i in range(first, last):
        rng = random.Random(f"row 21 step {i}")
        lines.append(run_case(o, random_case(rng, i)))
    return lines


HEADER = (tm.HEADER.rstrip("\n") + "\n# then: | other_civ towns(x,y,owner,size,palace; city slots 3..) words_after(mover>other,other>mover)\n"
          f"# type {DIPLOMAT}: land, 2 moves, a0 d1 h1 f1, role {ROLE}; all others role 0\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    with multiprocessing.Pool() as pool:
        parts = pool.map(work, [(i, min(i + 125, CASES)) for i in range(0, CASES, 125)], chunksize=1)
    lines = [line for part in parts for line in part]
    body = HEADER + "\n".join(lines) + "\n"

    def share(test):
        return sum(bool(test(line.split(" | ")[0].split(), line.split(" | ")[1].split())) for line in lines)
    report = {
        "binary": "civ2.bak, Test of Time 1.1, unpatched",
        "binary_sha256": hashlib.sha256((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()).hexdigest(),
        "command": "python3 tools/civ_talks_step_check.py --report docs/evidence/civ-talks-step.json --vectors docs/evidence/civ-talks-step-vectors.txt",
        "routine": "0x54c69b; as in tools/treaty_move_check.py the battle 0x541425 runs up to MAKEAGGRESSION 0x5424cc",
        "cases": len(lines),
        "shares": {"battles": share(lambda f, _: "AGGRESSION:" in f[12]),
                   "captures": share(lambda f, _: "CAPTURE:" in f[12]),
                   "expelled Diplomats": share(lambda f, _: expelled(f))},
        "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(), "scope": __doc__.strip(),
    }
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "shares", "vectors_sha256")}))


def expelled(f):
    before = {u.split(",")[0]: u.split(",") for u in f[8].split("+")}
    after = {u.split(",")[0]: u.split(",") for u in f[15].split("+")}
    return any(before[s][1] == str(DIPLOMAT) and len(after[s]) > 3 and after[s][2:4] != before[s][3:5] for s in before)


if __name__ == "__main__":
    main()
