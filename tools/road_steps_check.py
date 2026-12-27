#!/usr/bin/env python3
"""Movement where a move is not three road steps: the first row of @COSMIC, byte 0x5f5eb8, at 1, 2, 4 and 5.

Two probes of the unpatched civ2.bak that were made with 3, run again on the same harness:

  allowance  a unit's whole movement 0x568da2: hit points lost, Nuclear Power, Lighthouse, Magellan's (movement_allowance_check.py)
  step       one step of the move routine 0x54c69b, for a person and for a computer player: what it costs, whether the roll
             lets a unit go on that has less left, what is left (movement_step_check.py, whose stand-ins and lines it keeps,
             with the multiplier at the end; without its kinds `zone`, `edge` and `computer`, which do not count movement)

  python3 tools/road_steps_check.py --write | --check
"""
import argparse
import hashlib
import json
import os
import random
import struct
import sys
from pathlib import Path

import edition_case_check as case
import edition_pair_check as pairing
import movement_step_check as steps
from research_check import OriginalCost

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
VECTORS, REPORT = EVIDENCE / "road-steps-vectors.txt", EVIDENCE / "road-steps.json"
PARTS = (1, 2, 4, 5)
KINDS = {"plain": 180, "stack": 20, "capture": 40, "aboard": 20, "board": 20, "ship": 30, "air": 30}
position = steps.position


def in_parts(parts):
    def moved(v):
        state = position(v)
        state["world"]["cosmic"] = [parts, *steps.worlds.COSMIC[1:]]
        state["types"][steps.MOVER]["type_moves"] = parts * v["moves"]
        for other, moves in ((steps.OTHER_LAND, 1), (steps.OTHER_SHIP, 3), (steps.OTHER_AIR, 6)):
            state["types"][other]["type_moves"] = parts * moves
        return state
    return moved


def context(parts, kind, number):
    v = steps.context(kind, number)
    rng = random.Random(f"road steps {parts} {kind} {number}")
    whole = parts * v["moves"]
    v["spent"] = rng.choice((0, rng.randrange(whole), whole - 1))
    return v


def setup(pair):
    world = steps.worlds.World(pair, [(steps.MOVE, 0x59062C, 2)])

    def run(job):
        steps.position = in_parts(job[0])
        return [f"{steps.step(pair.tot, world, context(*job))} {job[0]}"]
    return run


def allowances(binary):
    o, rng = OriginalCost(binary), random.Random("road steps")
    o.cpu.mem_write(0x5F5C18, b"\xff" * 28)
    city = bytearray(92)
    city[10] = 1
    struct.pack_into("<I", city, 86, 1)
    o.cpu.mem_write(0x5FD150, bytes(city))
    lines = []
    for number in range(800):
        parts = PARTS[number % 4]
        moves, domain, flags = rng.randrange(13), rng.randrange(3), rng.choice((0, 32))
        hp, damage = rng.choice((10, 20, 40)), rng.randrange(36)
        persist, nuclear, lighthouse, magellan = (rng.randrange(2) for _ in range(4))
        unit = bytearray(40)
        unit[9], unit[12] = 1, damage
        o.cpu.mem_write(0x607C58, bytes(unit))
        o.cpu.mem_write(0x607736, b"\xff\xff" * 28)
        for address, value, form in (
                (0x5F5EB8, parts, "<B"), (0x5F470A, parts * moves, "<B"), (0x5F4709, domain, "<B"), (0x5F4704, flags, "<H"),
                (0x5F470E, hp, "<B"), (0x607638, 16 * persist, "<H"), (0x607736 + 6, 0 if lighthouse else -1, "<h"),
                (0x607736 + 24, 0 if magellan else -1, "<h"), (0x6076D2 + 59, 2 if nuclear else 0, "<B")):
            o.write(address, value, form)
        for civ in range(8):
            o.cpu.mem_write(0x5F68A0 + 3348 * civ + 96, bytes(13))
        o.write(0x5F68A0 + 3348 + 96 + 59 // 8, 1 << 59 % 8 if nuclear else 0, "<B")
        o.cpu.mem_write(0x108000, struct.pack("<II", 0x100000, 0))
        o.cpu.reg_write(o.sp, 0x108000)
        o.cpu.emu_start(0x568DA2, 0x100000, count=10000)
        assert o.cpu.reg_read(o.ip) == 0x100000
        lines.append(" ".join(map(str, ("allowance", parts, moves, domain, flags, hp, damage, persist, nuclear, lighthouse, magellan,
                                        o.cpu.reg_read(o.ax)))))
    return lines


def build():
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    jobs = [(parts, kind, i) for parts in PARTS for kind, count in KINDS.items() for i in range(count)]
    moved = case.spread(setup, jobs)
    whole = allowances(binary)
    text = ("# tools/road_steps_check.py. allowance: road steps to a move, moves, domain, flags, hit points, damage, damage persists, Nuclear\n"
            "# Power, Lighthouse, Magellan's -> 0x568da2. The rest: a step in the form of movement-step-vectors.txt and the road steps to a move.\n"
            + "\n".join(whole + moved) + "\n")
    rolls = [line.split() for line in moved if line.split()[19] != "0"]
    report = {"source": "native probe", "command": "python3 tools/road_steps_check.py --check",
              "binary_sha256": hashlib.sha256(binary).hexdigest(), "road_steps_to_a_move": PARTS, "allowances": len(whole),
              "steps": len(moved), "steps_that_rolled": {str(p): sum(f[-1] == str(p) for f in rolls) for p in PARTS},
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    return text, json.dumps(report, indent=2) + "\n"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    text, report = build()
    print(json.dumps({k: v for k, v in json.loads(report).items() if k != "scope"}, indent=1))
    if a.write:
        VECTORS.write_text(text)
        REPORT.write_text(report)
    if a.check and (VECTORS.read_text(), REPORT.read_text()) != (text, report):
        sys.exit("does not regenerate")


if __name__ == "__main__":
    main()
