#!/usr/bin/env python3
"""Original move of a nuclear missile into an undefended enemy city: the branch 0x54e6e8 of the
unit move routine 0x54c69b(unit, direction, 3) (#562, #564), on the harness of
tools/helicopter_capture_check.py (itself tools/air_units_check.py's).

An air unit of range above 0 or a ship whose attack is 99 or more does not stop at OCCUPY: with the
execute bit (`0x65b63c & 2`) it calls the blast `0x540a13(civ, x, y, 1)` of tools/nuclear_check.py
(replaced here by the case's answer: 0 is the SDI interception, anything else a detonation; the
blast itself is verified by tools/nuclear_check.py). A refused blast ends the missile
(`0x56c376(unit, 1)`, recorded KILL) and sends the message `0x45711a(0x7c)`; a detonation clears the
counter byte `0x5f68f8[civ][victim]`. Units of attack below 99, land units and helicopters keep the
paths of the capture probe. The vectors hold synthetic maps and numbers only.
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
import air_units_check as au  # noqa: E402
import helicopter_capture_check as hc  # noqa: E402
import sea_transport_check as sea  # noqa: E402

BLAST, KILL, COUNTER, FLAGS = 0x540A13, 0x56C376, 0x5F68F8, 0x65B63C
CAPTURE = 0x53C765
MISSILE_AIR, MISSILE_SEA, NEAR_SEA = 46, 47, 48
au.UNIT_TYPES[MISSILE_AIR] = (1, 12, 1, 99, 0, 1, 3, 0, au.MISSILE)
au.UNIT_TYPES[MISSILE_SEA] = (2, 5, 0, 120, 1, 1, 1, 0, 1)
au.UNIT_TYPES[NEAR_SEA] = (2, 5, 0, 98, 1, 1, 1, 0, 1)
LOCAL, ENEMY = au.LOCAL, au.ENEMY


class Original(hc.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address in (BLAST, KILL):
            self.cpu.hook_add(UC_HOOK_CODE, self._seen(address), begin=address, end=address)
        self.case = None

    def _seen(self, address):
        def hook(cpu, _address, _size, _):
            args = struct.unpack("<4i", cpu.mem_read(cpu.reg_read(self.sp) + 4, 16))
            result = 0
            if address == BLAST:
                self.popups.append(f"BLAST:{args[0]}:{args[1]}:{args[2]}:{args[3]}")
                result = self.case["blast"]
            else:
                self.popups.append(f"KILL:{args[0]}:{args[1]}")
                self.w(au.UNITS + 40 * args[0] + 0x1E, 0, "<I")
            self._return(cpu, result)
        return hook


def random_case(rng, kind):
    case = hc.random_case(rng, "ship" if kind == "ship" else "aircraft")
    mover = case["units"][0]
    if kind == "missile":
        mover["type"] = MISSILE_AIR
        mover["damage"] = 0
        mover["counter"] = 0
        case["terrain"][mover["at"]] = rng.randrange(10) if rng.random() < 0.6 else au.OCEAN
    elif kind in ("sea", "near"):
        mover["type"] = MISSILE_SEA if kind == "sea" else NEAR_SEA
        mover["damage"] = 0
        case["terrain"][mover["at"]] = au.OCEAN
        mover["spent"] = 0
    case["blast"] = rng.choice((0, 1, 1, 2))
    case["flags"] = rng.choice((3, 3, 3, 1, 2))
    case["counter"] = rng.choice((0, 1, 5, 200))
    return case


def run_case(o, case):
    dest = au.setup(o, case)
    mover = case["units"][0]
    o.mover = mover["slot"]
    o.case = case
    for civ in range(8):
        for other in range(8):
            o.w(COUNTER + 3348 * civ + other, case["counter"], "<B")
    before = {"origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest)}
    result = o.call(sea.MOVE, mover["slot"], case["direction"], case["flags"])
    after = {u["slot"]: au.unit_state(o, u["slot"]) for u in case["units"]}
    line = au.encode(case, before, {
        "result": result, "popups": o.popups, "draws": o.draws, "seed": o.seed, "units": after,
        "origin": sea.stack(o, mover["at"]), "dest": sea.stack(o, dest),
        "owner": o.r(sea.TILE_BASE + sea.stored(*dest) * 6 + 5, "<B") >> 4})
    return f"{line} {case['blast']} {case['flags']} {case['counter']} " + ",".join(
        str(o.r(COUNTER + 3348 * civ + other, "<B")) for civ in (LOCAL,) for other in range(8))


KINDS = ("missile", "missile", "missile", "sea", "near", "aircraft", "ship")
HEADER = hc.HEADER.replace(
    "-> result popups", "blast(answer of 0x540a13) flags(0x65b63c) counter(initial byte) -> result popups"
    "(BLAST:civ:x:y:missile, KILL:slot:1)"
) + ("# after the units: the eight counter bytes 0x5f68f8[civ 1][0..7] (the victim is civ 2)\n"
     "# types 46 (air, range 1, attack 99), 47 (ship, attack 120) and 48 (ship, attack 98) join the air probe's types\n")


def run(binary, count, seed=5643):
    o = Original(binary)
    rng = random.Random(seed)
    return [run_case(o, random_case(rng, KINDS[i % len(KINDS)])) for i in range(count)]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    parser.add_argument("--cases", type=int, default=600)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    lines = run(binary, args.cases)
    text = HEADER + "\n".join(lines) + "\n"
    summary = {"cases": len(lines), "blast": sum("BLAST:" in l for l in lines),
               "kill": sum("KILL:" in l for l in lines), "occupy": sum("OCCUPY" in l for l in lines)}
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "routine": "0x54c69b branch 0x54e6e8", "summary": summary,
              "declaration": " ".join(__doc__.split()),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    if args.vectors:
        args.vectors.write_text(text)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
