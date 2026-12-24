#!/usr/bin/env python3
"""Original computer purchase phase (C06, #792): what a computer civ pays towards a city's
production each turn, the block 0x4c821f..0x4c8b58 of the city production routine 0x4c6208(city),
executed from the unpatched civ2.bak under Unicorn.

The block is entered with the routine's own frame: the city, its owner (-0x80) and the net shields
of the turn (-0x28), and left at 0x4c8b58, or at 0x4c8a79 where the ALMOSTWONDER notice starts.
Original callees run unchanged: the tile's landmass 0x5701fc and occupant 0x57054f, the clamp
0x566a30. Replaced (declared in the report) by the case's answers, calls recorded: the production
chooser 0x434d81(city, 99), the spaceship test 0x487cfd(civ) and the space-race test 0x5537c9(civ).
The vectors hold synthetic numbers only.

  CIVTOT_HOME=... python3 tools/ai_purchase_check.py --report docs/evidence/ai-purchase.json \\
      --vectors docs/evidence/ai-purchase-vectors.txt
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
import pollution_check as p  # noqa: E402

START, END, NOTICE = 0x4C821F, 0x4C8B58, 0x4C8A79
CHOOSE, SHIP, RACE = 0x434D81, 0x487CFD, 0x5537C9
ROWS, SUPPORT = 0x6537FC, 0x6537E8
GOLD, GROUPS, ACTIVE, POLICY = p.CIVS + 10, p.CIVS + 31, p.CIVS + 0xE0, p.CIVS + 0x9D0
GROUP_MIN, GROUP_MAX, RICHEST_RANKED = 0x6287E8, 0x6287EC, 0x607770
IMPROVEMENT_COST, UNIT_COST, UNIT_ROLE = 0x5F6684, 0x5F4710, 0x5F4712
FRAME, LANDMASS, CASES = 0x10E000, 5, 2000
GOLDS = (0, 7, 63, 64, 200, 500, 999, 1000, 1001, 1500, 1999, 2000, 2001, 2499, 2500, 2501, 5000, 20000, -100)


class Original(p.Original):
    entry = {"start": START, "end": END, "notice": NOTICE}
    questions = (CHOOSE, SHIP, RACE)
    owner_slot, net_slot = -0x80, -0x28

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.case = None
        for address, action in zip(self.questions, (self._choose, self._ship, self._race)):
            self.cpu.hook_add(UC_HOOK_CODE, action, begin=address, end=address)
        self.cpu.hook_add(UC_HOOK_CODE, self._almost, begin=self.entry["notice"], end=self.entry["notice"])

    def _choose(self, *_):
        self.events.append("CHOOSE:%d:%d" % self.args(2))
        self.w(p.CITIES + 92 + 0x3B, self.case["item"], "<b")
        self.back(0)

    def _ship(self, *_):
        civ = self.args(1)[0]
        self.events.append(f"SHIP:{civ}")
        self.back(self.case["ships"] >> civ & 1)

    def _race(self, *_):
        self.events.append("RACE:%d" % self.args(1))
        self.back(self.case["race"])

    def _almost(self, cpu, *_):
        self.events.append("ALMOSTWONDER")
        cpu.reg_write(self.ip, self.entry["end"])

    def block(self, city, owner, net):
        from unicorn.x86_const import UC_X86_REG_EBP
        self.events = []
        self.cpu.mem_write(FRAME - 0x1500, b"\xa5" * 0x1500)  # a read of an unset slot must show
        for offset, value in ((8, city), (self.owner_slot, owner), (self.net_slot, net)):
            self.cpu.mem_write(FRAME + offset, struct.pack("<i", value))
        self.cpu.reg_write(UC_X86_REG_EBP, FRAME)
        self.cpu.reg_write(self.sp, FRAME - 0x1500)
        self.cpu.emu_start(self.entry["start"], self.entry["end"], count=1_000_000)
        assert self.cpu.reg_read(self.ip) == self.entry["end"]


def a_case(rng):
    item = rng.choice((rng.randrange(0, 80), rng.randrange(0, 80), 45, 45, -1, -1, rng.randrange(-35, -1), rng.randrange(-35, -1),
                       -35, -36, -37, -38, -39, *(rng.randrange(-67, -39) for _ in range(5))))
    cost, rows = rng.choice((2, 5, 8, 12, 20, 40, 60, 200)), rng.choice((6, 8, 10, 10, 12, 14))
    owner = rng.randrange(1, 8)
    full = cost * rows
    stock = rng.choice((0, 0, 3, full // 3, full // 2, full - 40, full - 5, full - 1, full, full + 5, -3, rng.randrange(full + 1)))
    policy = rng.choice((0, 1, 1, 2, 3, 4, 4, 5))
    group_max = rng.randrange(5)
    group_min = rng.randrange(group_max + 1)
    return {"item": item, "before": rng.choice((item, 3, -7)), "cost": cost, "rows": rows,
            "stock": max(-32768, min(32767, stock)), "owner": owner,
            "humans": rng.choice((2, 2, 4, 6, 0x90, 1 << owner, 0xFE & ~(1 << owner))),
            "flags": rng.choice((0, 0, 0, 1, 1, 0x20, 0x21, 0x8002)), "unit": int(rng.random() < 0.75), "tileowner": rng.choice((owner, owner, 15)),
            "sea": int(rng.random() < 0.1), "policy": policy, "role": rng.choice((policy, policy, 0, 1, 4, 5, 6)), "net": rng.choice((0, 0, 1, 5, 30)),
            "gold": [rng.choice(GOLDS) for _ in range(8)], "group": rng.choice((0, group_min, group_max, group_max + 1, group_max + 2, 7)),
            "min": group_min, "max": group_max, "ships": rng.choice((0, 0, 2, 4, 0xFE)), "race": rng.randrange(2), "active": rng.choice((0, 0, 1, 9)),
            "difficulty": rng.randrange(6), "ranks": [rng.randrange(8) for _ in range(8)], "reference": rng.randrange(8), "first": rng.randrange(8),
            "shields": rng.choice((0, 5, 40, 300)), "support": rng.choice((0, 0, 3, 8)), "built": rng.choice((-1, -1, -1, -2, 1)), "quiet": rng.choice((0, 0, 0, 1))}


def run_case(o, case):
    o.reset()
    o.case = case
    n = 200
    tile = bytes((10 if case["sea"] else 2, 2 | case["unit"], 0, LANDMASS, 0xFF, case["tileowner"] << 4))
    for address, value, fmt in ((0x6705A0, 20, "<h"), (0x6705A2, 20, "<h"), (0x6705A4, n, "<h"), (p.CURRENT_MAP, 0, "<i"),
                                (0x5DEAA8, p.TILE_BASE, "<i"), (0x6031B8, case["quiet"], "<h"), (0x607652, 0, "<B"),
                                (0x60765B, case["humans"], "<B"), (0x607658, case["difficulty"], "<B"),
                                (RICHEST_RANKED, case["reference"], "<B"), (RICHEST_RANKED + 1, case["first"], "<B"),
                                (ROWS, case["rows"], "<i"), (p.SHIELDS, case["shields"], "<i"), (SUPPORT, case["support"], "<i")):
        o.w(address, value, fmt)
    o.put(p.TILE_BASE, tile * n)
    o.put(RICHEST_RANKED + 2, bytes(case["ranks"]))
    p.put_city(o, 1, 4, 4, case["owner"], 5, flags=case["flags"])
    o.w(p.CITIES + 92 + 0x3B, case["before"], "<b")
    o.w(p.CITIES + 92 + 0x1E, case["stock"], "<h")
    for i in range(80):  # every item costs the same here; which item it is decides the rest
        o.w(UNIT_COST + 40 * i, case["cost"], "<B")
        o.w(UNIT_ROLE + 40 * i, case["role"], "<b")
        o.w(IMPROVEMENT_COST + 8 * i, case["cost"], "<B")
    for civ in range(8):
        o.w(GOLD + p.CIV_SIZE * civ, case["gold"][civ], "<i")
    base = p.CIV_SIZE * case["owner"]
    group = (-case["item"] - 40) // 7 if case["item"] <= -40 else 0
    for g in range(4):  # the other groups hold values that would change the answer
        mine = g == group
        o.w(GROUPS + base + g, case["group"] if mine else 3 * (case["group"] == 0), "<B")
        o.w(GROUP_MIN + g, case["min"] if mine else 6, "<B")
        o.w(GROUP_MAX + g, case["max"] if mine else 0, "<B")
    for t in range(80):
        o.w(ACTIVE + base + t, case["active"] if t == 45 else 3 * (case["active"] == 0), "<B")
    o.w(POLICY + base + LANDMASS, case["policy"], "<B")
    o.put(p.WONDERS, b"\x05\x00" * 28)
    if case["item"] <= -40:
        o.w(p.WONDERS + 2 * (-case["item"] - 40), case["built"], "<h")
    o.block(1, case["owner"], case["net"])
    golds = [o.r(GOLD + p.CIV_SIZE * civ, "<i") for civ in range(8)]
    assert all(a == b for i, (a, b) in enumerate(zip(golds, case["gold"])) if i != case["owner"])
    return {"events": ";".join(o.events) or "-", "stock": o.r(p.CITIES + 92 + 0x1E, "<h"), "gold": golds[case["owner"]]}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--report", type=Path)
    parser.add_argument("--vectors", type=Path)
    args = parser.parse_args()
    home = os.environ.get("CIVTOT_HOME")
    if not home:
        raise SystemExit("CIVTOT_HOME is not set")
    binary = (Path(home) / "civ2.bak").read_bytes()
    o, rng, lines, shares = Original(binary), random.Random("C06 purchase"), [], {}
    for _ in range(CASES):
        case = a_case(rng)
        out = run_case(o, case)
        lines.append(p.encode("purchase", case, out))
        paid = "paid" if out["gold"] < case["gold"][case["owner"]] else "refunded" if out["gold"] > case["gold"][case["owner"]] else "gold unchanged"
        for tag in {e.split(":")[0] for e in out["events"].split(";")} - {"-"} | {paid}:
            shares[tag] = shares.get(tag, 0) + 1
    body = ("# purchase inputs -> outputs (tools/ai_purchase_check.py). item is what the city builds after the chooser\n"
            "# (CHOOSE) if it was asked; gold and ranks are per civ 0..7; group, min and max belong to the item's wonder group.\n"
            + "\n".join(lines) + "\n")
    report = {"binary_sha256": hashlib.sha256(binary).hexdigest(),
              "edition": p.TOT, "rule": "C06",
              "reference": f"{p.CLEANROOM}, docs/algorithms/C06-city-production-and-purchasing.md: an index, no address or text taken; the block "
                           "was found by its gold limits 2500 and 2000 inside civ2.bak's production routine",
              "command": "python3 tools/ai_purchase_check.py --report docs/evidence/ai-purchase.json --vectors docs/evidence/ai-purchase-vectors.txt",
              "mutations": "docs/evidence/mutations/ai-purchase.json",
              "routine": "0x4c6208 (city production), its block 0x4c821f..0x4c8b58",
              "replacement_callees": {"0x434d81": "production chooser: recorded, the case's item is built after it",
                                      "0x487cfd/0x5537c9": "spaceship and space-race tests: the case's answers, recorded",
                                      "0x4c8a79..0x4c8b58": "the ALMOSTWONDER notice (UI): recorded, skipped"},
              "cases": len(lines), "shares": dict(sorted(shares.items())),
              "vectors_sha256": hashlib.sha256(body.encode()).hexdigest(),
              "scope": "The block with a supplied frame, not the whole routine; the DefenderLost flag's clearing at 0x4c8b58 is outside it.",
              "not_reached": ["the producers of the landmass policy, the wonder counts and the humans' fewest and most", "a power rank of 8, which divides by zero",
                              "wonder groups' numbering beyond the item's own"],
              "uncertain": ["the meaning of the bytes 0x607770 and 0x607771 beyond their use as civ numbers"]}
    if args.vectors:
        args.vectors.write_text(body)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "shares", "vectors_sha256")}))


if __name__ == "__main__":
    main()
