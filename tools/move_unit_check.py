#!/usr/bin/env python3
"""The event action MOVEUNIT: which units it sends where. Executed from the unpatched civ2.bak under Unicorn.

Each context is an Events.txt body written here. The original's own parser 0x4d3e44 reads it, and its dispatcher 0x4d3ae8
runs the action 0x4d26e2 over a table of units. Out come the units whose record changed; anything but the orders
(`+0x11` = 0x0c), the mission (`+0x0e` = 0x37) and the destination (`+0x14`) fails the run.

**A unit's name.** The original compares the type the event names with the number of the unit's *slot* (0x4d284c), so that a
named type moves the one unit that happens to stand in that slot. ToTPP mends it (`[MoveUnitEvent]`, a jump at that
instruction to a comparison with the unit's type). Contexts of kind `T` have the mended comparison in its place, those of kind
`O` name ANYUNIT and run as shipped. `slot` in the report counts what the shipped comparison does with a named type.

Replaced beside what event_words_check.py replaces: nothing.

  CIVTOT_HOME=... python3 tools/move_unit_check.py --report docs/evidence/move-unit.json --vectors docs/evidence/move-unit-vectors.txt
"""
import argparse
import hashlib
import json
import os
import random
import struct
from collections import Counter
from pathlib import Path

import event_words_check as words
import no_schism_check as events

UNIT, COUNT, ATTACK = 0x607C58, 0x607666, 0x5F470C
COMPARE, SAME, OTHER = 0x4D284C, 0x4D286D, 0x4D2855
ORDERS = (*[0xFF] * 12, 0, 1, 2, 2, 2, 2, 3, 4, 7, 0x0B, 0x0C, 0x10, 0x1B)
MISSILE = 9                                              # the type with an attack of 99


class Original(words.Original):
    def __init__(self, binary):
        super().__init__(binary)
        self.mended = False
        self.hook(COMPARE, lambda *_: self.compare())
        self.cpu.ctl_flush_tb()

    def compare(self):
        from unicorn.x86_const import UC_X86_REG_EAX, UC_X86_REG_EBP, UC_X86_REG_EIP
        if self.mended:
            wanted = self.cpu.reg_read(UC_X86_REG_EAX)
            slot = self.r(self.cpu.reg_read(UC_X86_REG_EBP) - 0x2C)
            kind = self.r(UNIT + 40 * slot + 8, "<B")
            self.cpu.reg_write(UC_X86_REG_EIP, SAME if kind == wanted else OTHER)

    def run(self, case, mended):
        assert self.parse(case["text"]), case["text"]
        self.mended, self.log, self.reached = mended, [], []
        record = self.records[-1]
        self.w(events.ALIVE, case["alive"], "<B")
        self.w(words.HUMANS, case["humans"], "<B")
        self.w(record + words.ATTACKER, case["attacker"])
        self.w(record + words.DEFENDER, case["defender"])
        self.w(ATTACK + 40 * MISSILE, 99, "<B")
        self.w(COUNT, len(case["units"]), "<h")
        for i, (x, y, kind, owner, orders, where, alive) in enumerate(case["units"]):
            raw = struct.pack("<3hHBBBBBBBBBB2h2h2hIHI", x, y, where, 0, kind, owner, 0, 0, 0, 0xFF, 0x58, 0, 0, orders, -1, -1, -1, -1, -1, -1,
                              alive, 0, 0)[:40]
            self.cpu.mem_write(UNIT + 40 * i, raw.ljust(40, b"\0"))
            self.w(UNIT + 40 * i + 30, alive, "<I")
        size = 40 * len(case["units"])
        before = bytes(self.cpu.mem_read(UNIT, size))
        self.call(events.DISPATCH, record, this=events.EVENTS)
        after = bytes(self.cpu.mem_read(UNIT, size))
        out = []
        for i in range(len(case["units"])):
            a, b = bytearray(before[40 * i:40 * i + 40]), after[40 * i:40 * i + 40]
            if bytes(a) == b:
                continue
            a[17], a[14] = 0x0C, 0x37
            a[20:24] = b[20:24]
            assert bytes(a) == b, (i, before[40 * i:40 * i + 40].hex(), b.hex())
            out.append((i, *struct.unpack_from("<2h", b, 20)))
        return out


def corners(rng):
    x, y = rng.choice((0, rng.randrange(20))), rng.choice((0, rng.randrange(14)))
    far, low = x + rng.randrange(8, 40), y + rng.randrange(6, 30)
    square = [(x, y), (far, y), (far, low), (x, low)]
    if rng.random() < 0.6:
        return square
    # Crooked: the original asks each corner for itself.
    return [(max(0, a + rng.randrange(-9, 10)), max(0, b + rng.randrange(-9, 10))) for a, b in square]


def random_case(rng, kinds):
    attacker, defender = rng.sample(range(8), 2)
    owner = rng.choice(range(8))
    word = events.CIVS[owner]
    if rng.random() < 0.2:
        word = rng.choice(("TriggerAttacker", "TriggerDefender", "TriggerReceiver", "Anybody", "Nobody Here"))
        owner = attacker if word == "TriggerAttacker" else defender
    kind = rng.choice((3, 5, 7, 12, 41, MISSILE))
    name = "ANYUNIT" if kinds == "O" or rng.random() < 0.3 else words.UNITS[kind]
    number = rng.choice(("All", "All", "ALL", "all", 0, 1, 1, 2, 3, 40))
    rect, goal = corners(rng), (rng.randrange(40), rng.randrange(30))
    cased = lambda word: rng.choice((word, word.upper(), word.lower()))       # a comment here and the file is refused
    lines = ["MOVEUNIT", f"unit={cased(name)}", f"owner={cased(word)}", "maprect",
             ",".join(f"{x},{y}" for x, y in rect), *(["map=0"] if rng.random() < 0.15 else []),
             "moveto", f"{goal[0]},{goal[1]}", f"numbertomove={number}"]
    units = []
    for slot in range(rng.choice((6, 14, 45))):
        x, y = rng.randrange(40), rng.randrange(30)
        units.append((x - (x + y) % 2 if x else y % 2, y, rng.choice((kind, kind, kind, kind, 3, 5, 7, 41, MISSILE)),
                      rng.choice((owner, owner, owner, rng.randrange(8))), rng.choice(ORDERS), int(rng.random() < 0.06), int(rng.random() > 0.08)))
    humans = rng.choice((0, 1 << rng.randrange(1, 8)))
    return {"text": events.event([events.killed("ANYBODY")], lines), "attacker": attacker, "defender": defender, "units": units,
            "named": name != "ANYUNIT", "alive": 0xFF if rng.random() < 0.8 else rng.randrange(256), "humans": humans}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--count", type=int, default=3000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    args = p.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, seen = Original(binary), random.Random("MOVEUNIT"), [], Counter()
    for index in range(args.count):
        kinds = "O" if index % 3 == 0 else "T"
        case = random_case(rng, kinds)
        moved = o.run(case, kinds == "T")
        seen["contexts " + kinds] += 1
        seen["units sent"] += len(moved)
        seen["contexts that send none"] += not moved
        if case["named"]:
            shipped = o.run(case, False)
            seen["slot: named type, as shipped otherwise than mended"] += shipped != moved
            seen["slot: named type, contexts"] += 1
        units = ";".join(",".join(map(str, u)) for u in case["units"])
        out = ";".join(",".join(map(str, m)) for m in moved) or "-"
        text = case["text"].replace("\n", "|")
        lines.append("\t".join(map(str, (kinds, case["attacker"], case["defender"], case["alive"], case["humans"], units, text, out))))
    body = ("# kind attacker defender living_civs persons units(x,y,type,owner,orders,map,alive) text -> slot,x,y of each unit sent\n"
            "# In a text | ends a line. Unit types are those of event-words-vectors.txt; type 9 has an attack of 99.\n" + "\n".join(lines) + "\n")
    report = {"binary": "civ2.bak, Test of Time 1.1, unpatched", "binary_sha256": hashlib.sha256(binary).hexdigest(), "evidence": "native probe",
              "command": "python3 tools/move_unit_check.py --report docs/evidence/move-unit.json --vectors docs/evidence/move-unit-vectors.txt",
              "seen": dict(sorted(seen.items())), "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(), "scope": __doc__.strip()}
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report["seen"], indent=1))


if __name__ == "__main__":
    main()
