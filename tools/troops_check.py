#!/usr/bin/env python3
"""A person's troops near a civ's cities: the count 0x524d40, the civ's turn to speak 0x529fbd with them (three contexts of four),
and the request in a talk that the person begins (0x453b85, one of four), in the unpatched ToT 1.1 civ2.bak under Unicorn.

The contexts are those of tools/audience_check.py with land units of the person's about the civ's cities, alone and in stacks, on
improved ground, in forts and at sea; some are marked (0x20) or counted (4) before. The boxes are answered from the context. The unit
flags, the byte for how long a unit works or flies, and what the person knows of the city are compared besides all that an audience
changes. Left out is the reckoning of the person's cities (0x4c5268) after its government has fallen. The draws of 0x529fbd come from the answers' own numbers.
"""

import argparse
from collections import Counter
import hashlib
import json
import multiprocessing
import os
from pathlib import Path
import sys

import audience_check as audience
import person_talks_check as person_talks
import whole_talks_check as whole
from audience_check import CITY, UNIT, tile

EVIDENCE = Path(__file__).resolve().parents[1] / "docs/evidence"
VECTORS, REPORT = EVIDENCE / "troops-vectors.txt", EVIDENCE / "troops.json"
CONTEXTS = 4000
KIND = "troops"
SIGNED, LAST_CITY, COUNT = 0x65A360, 0x65A384, 0x65A380
SCAN = (0x524D40, 0x5250C8)
CITIES = 64
ALLOWED = set(range(0x65A360, 0x65A390)) | set(range(0x5DC3A8, 0x5DC3AC)) | {CITY + 92 * k + i for k in range(CITIES) for i in range(14, 23)}
NEAR = ("INTRUDER", "INTRUDERS", "VIOLATOR", "VIOLATORS", "WITHDRAWN", "WITHDRAWN1", "ADMIRECITY", "NEARCITY", "PLEASECITY", "PLEASECITIES")
whole.YES.update({"VIOLATOR": 0, "VIOLATORS": 0})
whole.BOXES += ((person_talks.DRIFT, 0x52B2A4),)
AROUND = ((1, -1), (2, 0), (1, 1), (0, 2), (-1, 1), (-2, 0), (-1, -1), (0, -2), (2, -2), (2, 2), (-2, 2), (-2, -2), (1, -3), (3, -1), (3, 1),
          (1, 3), (-1, 3), (-3, 1), (-3, -1), (-1, -3), (4, 0), (0, 4))
extra = {}


def turn(index):
    return index % 4 != 3


def context(rng, c, person, civ):
    if not any(city[2] == civ for city in c["cities"]) or rng.random() < 0.3:
        c["cities"] = [[6, 4, civ, civ, 0], *([[14, 8, civ, person, 1]] if rng.random() < 0.6 else []),
                       *([[2, 8, person, person, 1]] if rng.random() < 0.8 else [])]
        c["works"], c["soldiers"] = [], []
    held = {tuple(city[:2]) for city in c["cities"]}
    for x, y, owner, _, _ in c["cities"]:
        for _ in range(rng.choice((0, 1, 1, 2, 3)) if owner == civ else 0):
            dx, dy = rng.choice(AROUND)
            at = ((x + dx) % (2 * person_talks.STORED), y + dy)
            if 0 <= at[1] < person_talks.HEIGHT and at not in held and all(tuple(u[:2]) != at or u[2] == person for u in c["soldiers"]):
                c["soldiers"] += [[*at, person] for _ in range(rng.choice((1, 1, 2, 5)))]
    c["sea"] = [at for at in c["sea"] if rng.random() < 0.3]
    kind = rng.random()
    word = 4 if kind < 0.6 else rng.choice((0, 0, 2, 2, 0x10, 8, 0x2000))
    for a, b in ((civ, person), (person, civ)):
        c["treaties"][a][b] = c["treaties"][a][b] & ~0x200E | word | 1
    c["stamps"][person][civ] = rng.choice((-1, c["turn"], c["turn"] - 1, c["turn"] - 2, c["turn"] - 3, c["turn"] - 20, c["turn"] - 20))
    if rng.random() < 0.4:
        c["governments"][person] = rng.choice((5, 6))
    marks = rng.choice((0, 0.5, 0.9))
    extra.update(signed=int(rng.random() < 0.1), marks=[0x20 * (rng.random() < marks) | 4 * (rng.random() < 0.08) for _ in range(200)],
                 ground=[[x, y, rng.choice((4, 8, 0x10, 0x30, 0x40, 0x14, 0x50))] for x, y in sorted({tuple(u[:2]) for u in c["soldiers"]})
                         if rng.random() < 0.5 and (x, y) not in held])


def put(o, c, soldiers):
    extra["marks"] = extra["marks"][:soldiers]
    for i, mark in enumerate(extra["marks"]):
        o.write(UNIT + 40 * i + 6, mark, "<H")
        o.write(UNIT + 40 * i + 15, 3, "<B")
    for x, y, bits in extra["ground"]:
        at = person_talks.TILES + 6 * tile(x, y) + 1
        o.write(at, o.read(at, "<B") | bits, "<B")
    for k in range(8):
        o.write(SIGNED + 4 * k, extra["signed"], "<I")
    extra["known"] = [bytes(o.cpu.mem_read(CITY + 92 * k + 14, 9)) for k in range(CITIES)]


def after(o, out, soldiers):
    marks = [(o.read(UNIT + 40 * i + 6, "<H"), o.read(UNIT + 40 * i + 15, "<B")) for i in range(soldiers)]
    if changed := [f"{i}.0:{m},{w}" for i, (m, w) in enumerate(marks) if (m, w) != (extra["marks"][i], 3)]:
        out["marks"] = "+".join(changed)
    known = [bytes(o.cpu.mem_read(CITY + 92 * k + 14, 9)) for k in range(CITIES)]
    if changed := [f"{k}.0:{now[0]}" for k, (now, was) in enumerate(zip(known, extra["known"])) if now != was]:
        out["known"] = "+".join(changed)


def text(index):
    ground = "+".join(",".join(map(str, row)) for row in extra["ground"]) or "-"
    return (f" speaks={int(turn(index))} signed={extra['signed']} marks={','.join(map(str, extra['marks'])) or '-'} ground={ground}")


class Original(audience.Original):
    troops = True

    def __init__(self, binary, rules, watched):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary, rules, False)
        # A local that nothing writes on some ways; the port takes 0 for it.
        self.cpu.hook_add(UC_HOOK_CODE, lambda *_: self.write(self.cpu.reg_read(self.bp) - 0x30, 0, "<i"), begin=0x529FD6, end=0x529FD6)
        self.cpu.hook_add(UC_HOOK_CODE, lambda *_: self.back(0), begin=0x4C5268, end=0x4C5268)
        for first, last in (SCAN, (person_talks.DRIFT, 0x52A90E)) if watched else ():
            self.cpu.hook_add(UC_HOOK_CODE, lambda _c, a, _s, _u: self.reached.add(a), begin=first, end=last - 1)
        self.cpu.ctl_flush_tb()

    def _named(self, key):
        if key in NEAR:
            return f".t{self.read(LAST_CITY, '<i')}.n{self.read(COUNT, '<i')}"
        return super()._named(key)


def work(job):
    first, last = job
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), audience.parse_rules_text(audience.RULES.read_text()), first % 1000 == 0)
    lines = []
    for index in range(first, last):
        try:
            lines.append(audience.run(o, index, sys.modules[__name__]))
        except Exception as error:
            raise RuntimeError(f"{index} at {o.cpu.reg_read(o.ip):#x}: {error}; {o.said}") from error
    return lines, o.reached


def wear():
    """0x470184..0x4702ed, a unit's marks at the start of its owner's turn: turn, slot, flags before and after."""
    o = Original((Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes(), audience.parse_rules_text(audience.RULES.read_text()), False)
    lines = []
    for turn_ in (*range(8), 101, 255):
        for slot in range(8):
            for flags in (0, 4, 0x20, 0x24, 0x2020):
                o.write(0x607648, turn_, "<h")
                o.write(UNIT + 40 * slot + 6, flags, "<H")
                o.cpu.reg_write(o.bp, 0x107000)
                o.cpu.reg_write(o.sp, 0x106E00)
                o.write(0x107000 - 4, slot, "<i")
                o.cpu.emu_start(0x470184, 0x4702ED, count=1000)
                assert o.cpu.reg_read(o.ip) == 0x4702ED
                lines.append(f"wear {turn_} {slot} {flags} {o.read(UNIT + 40 * slot + 6, '<H')}")
    return lines


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="fail unless the committed files regenerate")
    parser.add_argument("--count", type=int, default=CONTEXTS)
    args = parser.parse_args()
    with multiprocessing.Pool() as pool:
        worn = pool.apply(wear)
        parts = pool.map(work, [(at, min(at + 250, args.count)) for at in range(0, args.count, 250)], chunksize=1)
    lines = [line for part, _ in parts for line, _ in part]
    boxes, reached = Counter(), set().union(*(r for _, r in parts))
    for _, out in (one for part, _ in parts for one in part):
        for said in out["said"].split("+"):
            key, *rest = said.partition("#")[0].split(":")
            if key.split(".")[0] in (*NEAR, "TERMS", "SENATESCANDAL", "VIOLATE"):
                boxes[key.split(".")[0] + (f": {rest[-1]}" if rest else "")] += 1
    body = ("# Troops near a civ's cities (tools/troops_check.py), in the format of audience-vectors.txt: speaks 1 is the civ's turn to speak, 0 a\n"
            "# talk; signed a treaty of the last turn; marks the units' flags before; ground x,y,improvements; after it marks are flags,work of\n"
            "# a unit and known the civs that know a city; .t is the last city counted and .n the number of units. wear: turn, slot, flags of a\n"
            "# unit before and after the start of its owner's turn (0x470184..0x4702ed).\n" + "\n".join(worn + lines) + "\n")
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    report = {"source": "native probe", "binary_sha256": hashlib.sha256(binary).hexdigest(), "declaration": " ".join(__doc__.split()),
              "contexts": len(lines), "boxes": dict(sorted(boxes.items())),
              "instruction_starts_reached_by_a_sample": {name: sum(a <= x < b for x in reached) for name, a, b in
                                                         (("count", *SCAN), ("speech", person_talks.DRIFT, 0x52A90E))},
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest()}
    for path, content in ((REPORT, json.dumps(report, indent=1) + "\n"), (VECTORS, body)):
        if not args.check:
            path.write_text(content)
        elif path.read_text() != content:
            sys.exit(f"{path.name}: does not regenerate")
    print(json.dumps({k: report[k] for k in ("contexts", "boxes", "instruction_starts_reached_by_a_sample")}))


if __name__ == "__main__":
    main()
