#!/usr/bin/env python3
"""The barbarians' aircraft 0x50b725 and warships without a hold 0x50c6d0, run within the whole visit 0x509a51 of the unpatched civ2.bak (1.1).

The contexts, the machine and the columns are those of `tools/barbarian_unit_check.py`, whose mover is an aircraft, a missile or a warship here, with
enemies near it. Added: hit points, firepower, range, price, hold and flags of the types, veterans, the terrain's defence, the difficulty. Replaced and
recorded besides that tool's: the way home 0x4a3a6f (`home`, ported and proven as `go_home`) and the C library's rand 0x5b11d0, answered from the case.
At the end of a line stand the veterans (1 or 0 a unit) and the difficulty.

  python3 tools/barbarian_prowl_check.py --write | --check
"""
import collections
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import barbarian_unit_check as visit  # noqa: E402

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
VECTORS, REPORT = EVIDENCE / "barbarian-prowl-vectors.txt", EVIDENCE / "barbarian-prowl.json"
AIR, SHIPS, HOME, RAND = 0x50B725, 0x50C6D0, 0x4A3A6F, 0x5B11D0
visit.KINDS.update({26: (1, 6, 8, 2, 0, 0, 0), 27: (1, 10, 4, 3, 0, 3, 0), 28: (1, 8, 12, 1, 0, 0, 0), 29: (1, 6, 10, 3, 0, 0, 0), 44: (1, 12, 18, 0, 0, 0, 0),
                    45: (1, 16, 99, 0, 0, 0, 0), 40: (2, 3, 10, 2, 0, 2, 0), 42: (2, 5, 1, 9, 8, 4, 0)})
MISSILES, SUBMARINES = (44, 45), (40,)
# type: (range, hit points, firepower, price)
MORE = {26: (1, 20, 1, 8), 27: (1, 20, 2, 6), 28: (2, 20, 2, 12), 29: (0, 20, 2, 10), 44: (1, 10, 3, 6), 45: (1, 10, 1, 16), 36: (0, 30, 1, 6), 40: (0, 30, 2, 6),
        42: (0, 40, 2, 16), 32: (0, 10, 1, 4), 35: (0, 30, 1, 5), 19: (0, 20, 1, 5), 9: (0, 20, 1, 5)}
PLAIN = (0, 10, 1, 3)
DEFENCES = (2, 2, 2, 4, 6, 2, 2, 3, 3, 3, 2)
COUNT, RAIDS = 3000, 1000


class Original(visit.Original):
    def __init__(self, binary):
        super().__init__(binary)
        self.reached = set()
        super().hook(HOME, lambda *_: (self.log.append("home"), self.back(0)))
        super().hook(RAND, lambda *_: self.rand())
        self.cpu.hook_add(self.code, lambda *_: self.poke(), begin=visit.ROUTINE, end=visit.ROUTINE)
        self.cpu.hook_add(self.code, lambda _, at, *__: self.reached.add(at), begin=AIR, end=0x50CB6C)
        self.cpu.ctl_flush_tb()

    def hook(self, address, call):
        if address not in (AIR, SHIPS):
            super().hook(address, call)

    def rand(self):
        value = self.case["draws"][len(self.draws) % 64]
        self.draws.append(value)
        self.back(value)

    def poke(self):
        for t in visit.KINDS:
            reach, hits, fire, price = MORE.get(t, PLAIN)
            for at, value in ((0xB, reach), (0xE, hits), (0xF, fire), (0x10, price)):
                self.w(visit.TYPES + 40 * t + at, value, "<b")
            if t in MISSILES:
                self.w(visit.TYPES + 40 * t + 4, 0x1000)
            if t in SUBMARINES:
                self.w(visit.TYPES + 40 * t + 4, 8)
        for t, value in enumerate(DEFENCES):
            self.w(visit.TERRAINS + 24 * t + 1, value, "<b")
        for slot, u in enumerate(self.case["units"]):
            self.w(visit.UNITS + 40 * slot + 6, 0x2000 if u.get("veteran") else 0, "<H")
        self.w(0x607658, self.case["difficulty"], "<B")
        self.cpu.mem_write(0x607736, b"\xff\xff" * 28)       # nobody has a wonder: none lengthens a ship's way


def context(rng):
    kind = rng.choice((26, 27, 27, 28, 28, 28, 29, 44, 45, 36, 36, 40, 40))
    afloat = visit.KINDS[kind][0] == 2
    while True:
        c = visit.random_case(rng)
        mover = c["units"][0]
        here = c["tiles"][visit.tile(mover["at"])]
        if not (2 <= mover["at"][1] < visit.H - 2) or (here[0] == visit.OCEAN) != afloat and afloat:
            continue
        break
    moves = 3 * visit.KINDS[kind][1]
    mover.update(type=kind, orders=rng.choice((0xFF, 0xFF, 0xFF, 1, 0xC)), wait=rng.choice((0, 0, 1)) if not afloat else 0,
                 spent=rng.choice((0, 0, 0, moves // 2, moves - 3, rng.randrange(moves))))
    c["units"] = [mover] + [u for u in c["units"][1:] if u["at"] != mover["at"]]
    taken = {u["at"] for u in c["units"]} | {k["at"] for k in c["cities"]}
    c["draws"] = [rng.randrange(1 << 15) for _ in range(64)]
    c["difficulty"] = rng.randrange(6)
    if rng.random() < 0.15:
        c["cities"] = []
        for t in c["tiles"]:
            if t[1] & 0xC2 == 2:
                t[1] &= ~2
        taken = {u["at"] for u in c["units"]}
    for _ in range(rng.choice((0, 1, 2, 4, 6))):
        dx, dy = rng.randrange(-6, 7), rng.randrange(-6, 7)
        at = ((mover["at"][0] + dx) % visit.W, mover["at"][1] + dy)
        if (dx + dy) % 2 or not 0 <= at[1] < visit.H or at in taken:
            continue
        ocean = c["tiles"][visit.tile(at)][0] == visit.OCEAN
        owner = rng.randrange(1, 8)
        taken.add(at)
        for _ in range(rng.choice((1, 1, 1, 2, 3))):
            c["units"].append({"type": rng.choice((32, 35, 36, 40, 42) if ocean else (2, 3, 4, 9, 19, 27, 28)), "owner": owner, "at": at, "spent": 0,
                               "last": -1, "wait": 0, "orders": 0xFF})
        t = c["tiles"][visit.tile(at)]
        t[1], t[3] = t[1] | 1, owner
    for u in c["units"]:
        u["veteran"] = rng.random() < 0.3
    return c


def raid(rng):
    """A bomber between garrisoned cities of others, some of its own land and some with barbarians beside them, and often with an own city as far as its
    fuel lasts."""
    while True:
        c = context(rng)
        mover = c["units"][0]
        if mover["type"] in (26, 28):
            break
    at, whole = mover["at"], 3 * visit.KINDS[mover["type"]][1]
    mover.update(orders=0xFF, wait=rng.choice((0, 0, 1)) if mover["type"] == 28 else 0)
    c["units"], c["cities"] = [mover], []
    for t in c["tiles"]:
        t[1] &= ~0xC3
    c["tiles"][visit.tile(at)][1] |= 1

    def place(steps):
        for _ in range(20):
            dx = rng.randrange(-2 * steps, 2 * steps + 1)
            dy = rng.choice((-1, 1)) * (2 * steps - abs(dx))
            to = ((at[0] + dx) % visit.W, at[1] + dy)
            if 2 <= to[1] < visit.H - 2 and to not in {k["at"] for k in c["cities"]} | {u["at"] for u in c["units"]}:
                return to
        return None

    def add(kind, owner, to):
        c["units"].append({"type": kind, "owner": owner, "at": to, "spent": 0, "last": -1, "wait": 0, "orders": 0xFF, "veteran": False})
        t = c["tiles"][visit.tile(to)]
        t[1], t[3] = t[1] | 1, owner

    def city(to, owner):
        t = c["tiles"][visit.tile(to)]
        t[0], t[1], t[2], t[3] = 2, t[1] | 2, rng.choice((1, 1, 3)), owner
        c["cities"].append({"at": to, "owner": owner, "size": rng.choice((3, 5, 6, 8, 9))})

    for _ in range(rng.choice((2, 3, 4))):
        to = place(rng.choice((1, 2, 3, 4)))
        if to:
            owner = rng.randrange(1, 8)
            city(to, owner)
            for _ in range(rng.choice((0, 1, 1, 2, 3))):
                add(3, owner, to)
            beside = [t for t in visit.around(to) if t not in {k["at"] for k in c["cities"]} | {u["at"] for u in c["units"]}]
            if beside and rng.random() < 0.3:
                add(4, 0, rng.choice(beside))
    home = rng.choice((1, 2, 3, 4))
    to = place(home) if rng.random() < 0.7 else None
    if to:
        city(to, 0)
    left = 3 * home + rng.randrange(3) if to and rng.random() < 0.6 else rng.randrange(3, whole + 1)
    mover["spent"] = whole - min(left, whole)
    return c


def build():
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, rng, lines, tally = Original(binary), random.Random("barbarian prowl"), [], collections.Counter()
    for number in range(COUNT + RAIDS):
        c = context(rng) if number < COUNT else raid(rng)
        outcome = o.visit(c)
        veterans = "".join(str(int(u["veteran"])) for u in c["units"])
        lines.append(f"{visit.encode(c, outcome, o)} {veterans} {c['difficulty']}")
        what = "home" if "home" in o.log else next((n for n in ("disband", "remove") if any(e.startswith(n) for e in o.log)), "mission %02x" % outcome[1][3])
        tally[f"{c['units'][0]['type']}: {what}"] += 1
    text = "# tools/barbarian_prowl_check.py; the columns of barbarian-unit-vectors.txt, then veterans and difficulty\n" + "\n".join(lines) + "\n"
    report = {"probe": "tools/barbarian_prowl_check.py", "edition": "ToT 1.1 (civ2.bak, unpatched)", "source": "native probe",
              "binary_sha256": hashlib.sha256(binary).hexdigest(), "routines": {"visit": "0x509a51", "aircraft": "0x50b725", "warships": "0x50c6d0"},
              "contexts": len(lines), "instructions_reached": len(o.reached), "tally": dict(sorted(tally.items())),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest()}
    return text, json.dumps(report, indent=2) + "\n"


def main():
    text, report = build()
    if "--write" in sys.argv[1:]:
        VECTORS.write_text(text)
        REPORT.write_text(report)
        print(report)
    same = VECTORS.read_text() == text and REPORT.read_text() == report
    print("ok" if same else "FAIL")
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main())
