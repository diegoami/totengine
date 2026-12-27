#!/usr/bin/env python3
"""Who is destroyed by an attack of its own that it wins: type flag 0x1000, "destroyed after attacking".

The unpatched civ2.bak moves a unit onto a neighbouring tile that holds units of civ 2: 0x54c69b(unit, direction, 3) under
Unicorn, through the whole battle 0x541425 to the return, in the harness of tools/air_units_check.py, whose stand-ins and
line format it keeps. The mover is a land unit, a ship or an aircraft, with the flag and without it, of a person (civ 1),
of a computer civ (civ 1 with nobody there) or of the barbarians, whole or damaged, veteran or not. The target stands
in the open, in a city of civ 2, in a fortress or at sea, alone or with others.

The battle ends in the attacker's loss, or in its victory; the report counts who is still there after a victory.
Static, not probed: a bribed unit changes its owner and its home, nothing the battle reads for this; the three callers of
the battle (0x51a1ea, 0x54e3d1, 0x54e423) reach the same end 0x54502c.

  python3 tools/spent_attacker_check.py --write | --check
"""
import argparse
import collections
import hashlib
import json
import os
import random
import sys
from pathlib import Path

import air_units_check as air
import sea_transport_check as sea

EVIDENCE = Path(__file__).resolve().parent.parent / "docs/evidence"
VECTORS, REPORT = EVIDENCE / "spent-attacker-vectors.txt", EVIDENCE / "spent-attacker.json"
SPENT = {24: (0, 1, 0, 15, 1, 1, 3, 0, air.MISSILE), 25: (0, 2, 0, 9, 2, 2, 1, 0, air.MISSILE),
         33: (2, 5, 0, 12, 2, 2, 2, 0, air.MISSILE | 1)}
KEPT = {26: (0, 1, 0, 15, 1, 1, 3, 0, 0), 34: (2, 5, 0, 12, 2, 2, 2, 0, 1)}
air.UNIT_TYPES.update({**SPENT, **KEPT})
MOVERS = [*SPENT, *SPENT, 44, *KEPT, 40]
WHO = {"person": (air.LOCAL, 2), "computer": (air.LOCAL, 0), "barbarians": (0, 2)}
TARGETS = ("open", "open", "city", "fortress", "sea")
CONTEXTS = 900


class Original(air.Original):
    """With the redraw 0x467d9d, which a computer's victory over a city's last defender reaches, left out."""

    def __init__(self, binary):
        from unicorn import UC_HOOK_CODE
        super().__init__(binary)
        self.cpu.hook_add(UC_HOOK_CODE, lambda cpu, *_: self._return(cpu, 0), begin=0x467D9D, end=0x467D9D)


def context(number):
    rng = random.Random(f"spent attacker {number}")
    who = list(WHO)[number % 3]
    owner, humans = WHO[who]
    mover = rng.choice(MOVERS)
    domain, moves, reach, *_, hp, _, _, _ = air.UNIT_TYPES[mover]
    target = rng.choice(TARGETS[:4] if domain == 0 else TARGETS)
    origin, direction = (10, 10), rng.randrange(8)
    dest = (10 + air.DX[direction], 10 + air.DY[direction])
    terrain = {t: air.OCEAN for t in sea.tiles_on_map()}
    for t in sea.window(origin):
        terrain[t] = rng.randrange(10) if rng.random() < 0.6 else air.OCEAN
    terrain[origin] = air.OCEAN if domain == 2 else rng.randrange(10)
    terrain[dest] = air.OCEAN if target == "sea" else rng.randrange(10)
    units = [{"type": mover, "owner": owner, "at": origin, "orders": 0xFF, "veteran": int(rng.random() < 0.3),
              "spent": 0, "counter": 0, "damage": rng.choice((0, 0, rng.randrange(10 * hp)))}]
    if not units[0]["damage"]:                          # a damaged unit has fewer moves, and none to spend
        units[0]["spent"] = rng.choice((0, 3 * moves - 3))
    for _ in range(rng.choice((1, 1, 2, 3))):
        kind = rng.choice((30, 34) if target == "sea" else (20, 21, 22))
        units.append({"type": kind, "owner": air.ENEMY, "at": dest, "orders": rng.choice((0xFF, 2)), "spent": 0, "counter": 0,
                      "damage": rng.choice((0, rng.randrange(8))), "veteran": int(rng.random() < 0.2)})
    for slot, u in zip(rng.sample(range(2, air.SLOTS), len(units)), units):
        u["slot"] = slot
    return {"kind": who, "variant": target, "terrain": terrain, "units": units, "placement": [u["slot"] for u in units],
            "direction": direction, "improvement": 0x40 if target == "fortress" else 0,
            "city_owner": air.ENEMY if target == "city" else -1, "dest_owner": air.ENEMY, "origin_improvement": 0,
            "origin_city": False, "seed": rng.randrange(1 << 31), "difficulty": rng.randrange(6), "humans": humans}


def build():
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o, lines, counts = Original(binary), [], collections.Counter()
    for number in range(CONTEXTS):
        c = context(number)
        lines.append(air.run_case(o, c))
        after = {r.split(",")[0]: r.split(",")[1] == "1" for r in lines[-1].split(" ")[15].split("+")}
        mover = c["units"][0]
        kind = "flagged" if air.UNIT_TYPES[mover["type"]][8] & air.MISSILE else "plain"
        won = any(not after[str(u["slot"])] for u in c["units"][1:])
        there = after[str(mover["slot"])]
        assert won or not there
        end = f"won, {'still there' if there else 'gone'}" if won else "lost"
        counts[f"{kind} {('land unit', 'aircraft', 'ship')[air.UNIT_TYPES[mover['type']][0]]} of {c['kind']}: {end}"] += 1
    text = air.HEADER.replace("civ 1 is the local human player", "the kind says whose the mover is: civ 1's, a person's or a "
                              "computer's, or the barbarians'") + "\n".join(lines) + "\n"
    report = {"source": "native probe", "command": "python3 tools/spent_attacker_check.py --check",
              "binary_sha256": hashlib.sha256(binary).hexdigest(), "contexts": CONTEXTS, "ends": dict(sorted(counts.items())),
              "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(), "scope": __doc__.strip()}
    return text, json.dumps(report, indent=2) + "\n"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--write", action="store_true")
    p.add_argument("--check", action="store_true")
    a = p.parse_args()
    text, report = build()
    print(json.dumps(json.loads(report)["ends"], indent=1))
    if a.write:
        VECTORS.write_text(text)
        REPORT.write_text(report)
    if a.check and (VECTORS.read_text(), REPORT.read_text()) != (text, report):
        sys.exit("does not regenerate")


if __name__ == "__main__":
    main()
