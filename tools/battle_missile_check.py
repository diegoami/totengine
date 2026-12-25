#!/usr/bin/env python3
"""Defended-tile missile strikes in unpatched Test of Time 1.1 (#823).

Run the move (0x54c69b, flags 3) through the real battle (0x541425) and
blast (0x540a13), including SDI's check and both unit-removal paths.
Ordinary-combat controls stop at 0x54399b before the first round.
"""

import argparse
import collections
import hashlib
import itertools
import json
import os
import random
from pathlib import Path

import air_units_check as air
import nuclear_check as nuclear
import sea_transport_check as sea

BATTLE = 0x541425
ROUNDS = 0x54399B
AFTER_BLAST = 0x543852
KILL = 0x56A8C2
COUNTER = 0x5F68F8
EVIDENCE = Path(__file__).resolve().parents[1] / "docs/evidence"
VECTORS = EVIDENCE / "battle-missile-vectors.txt"
REPORT = EVIDENCE / "battle-missile.json"
HEADER = (
    nuclear.HEADER
    + "# appended inputs before ->: attacker attack byte, domain, range, flags, target kind, SDI setup\n"
    + "# result is blast return (0 intercepted, 1 detonated), or -1 before ordinary rounds, or -2 for a move refusal\n"
    + "# appended outputs: move return (stopped for ordinary rounds), blast arguments, CRT draws, calls to the unit killer, victim counter\n"
)


class Original(nuclear.Original):
    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE

        # The human battle window calls these redraw and sound helpers.
        for address, pop in ((0x466686, 4), (0x467850, 8), (0x45A815, 0), (0x45A4B0, 0)):
            self.cpu.hook_add(UC_HOOK_CODE, self._fixed(0, pop), begin=address, end=address)
        for address, hook in (
            (BATTLE, self._battle), (ROUNDS, self._rounds), (nuclear.BLAST, self._blast),
            (AFTER_BLAST, self._result), (KILL, self._kill),
        ):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)
        self.cpu.ctl_flush_tb()

    def _battle(self, cpu, *_):
        self.battle_calls.append(tuple(self._arg(cpu, i) for i in range(1, 4)))

    def _rounds(self, cpu, *_):
        self.outcome = -1
        cpu.reg_write(self.ip, sea.SENTINEL)
        cpu.emu_stop()

    def _blast(self, cpu, *_):
        self.blast_calls.append(tuple(self._arg(cpu, i) for i in range(1, 5)))

    def _result(self, cpu, *_):
        self.outcome = cpu.reg_read(self.ax)

    def _kill(self, cpu, *_):
        self.killed.append(self._arg(cpu, 1))


def context(number, target_kind, sdi, attack, domain=1, attack_range=1, flags=air.MISSILE):
    rng = random.Random(823 + number)
    origin = (10, 10)
    east = 1
    target = (origin[0] + sea.DX[east], origin[1] + sea.DY[east])
    water = target_kind in ("sea", "coast", "land-ocean")
    terrain = {tile: 2 for tile in sea.tiles_on_map()}
    for tile in nuclear.block({"target": target}):
        terrain[tile] = air.OCEAN if target_kind == "sea" else rng.randrange(10)
    if water:
        terrain[target] = air.OCEAN
    if domain == 2:
        terrain[origin] = air.OCEAN
    elif domain == 0:
        terrain[origin] = 2

    cities = []
    if target_kind == "city":
        cities.append(dict(at=target, owner=2, size=rng.choice((1, 4, 7, 12)), sdi=sdi == "target"))
    if sdi in ("near", "far", "own"):
        # 0x566c40 gives 3 and 4 for vertical offsets of 6 and 8.
        cities.append(dict(at=(12, 18 if sdi == "far" else 16), owner=1 if sdi == "own" else 3,
                           size=5, sdi=True))

    air.UNIT_TYPES[46] = (domain, 4, attack_range, attack, 2, 1, 3, 0, flags)
    defender = 41 if target_kind == "bomber" else 31 if water else 20
    # Another unit at the origin, the defender's second unit, a nearby
    # third civ and a defender outside the blast make the footprint testable.
    units = [
        dict(slot=slot, at=at, type=kind, owner=owner, orders=0xFF, spent=0, counter=0, damage=0, veteran=0)
        for slot, at, kind, owner in (
            (0, origin, 46, 1),
            (1, target, defender, 2),
            (2, origin, 30 if terrain[origin] == air.OCEAN else 20, 1),
            (3, (11, 11), 30 if terrain[(11, 11)] == air.OCEAN else 20, 3),
            (4, (14, 14), 20, 2),
            (5, target, defender, 2),
        )
    ]
    if target_kind == "bomber":
        units.pop()  # a lone bomber in the open
    return {
        "kind": "battle-missile", "variant": target_kind, "sdi": sdi, "terrain": terrain,
        "units": units, "cities": cities, "seed": rng.getrandbits(31), "difficulty": 2,
        "humans": 0 if number % 3 == 0 else 2, "net": 1, "range": 4,
        "treaties": {(1, 2): 0x2001, (2, 1): 0x2001}, "verdict": 0,
        "answer": 0, "pick": -1, "target": target, "origin_flags": 0,
        "attacker": 1, "missile": 1,
        "memory": [rng.randrange(256) for _ in range(8)],
        "flags": {t: rng.choice((0, 4, 0x10, 0x3C, 0x40, 0xF0)) for t in nuclear.block({"target": target})
                  if not any(c["at"] == t for c in cities)},
        "placement": [u["slot"] for u in units],
        "fallout": rng.randrange(15), "attitudes": {(a, b): 30 for a in range(1, 4) for b in range(1, 4)},
        "direction": east, "attack": attack, "domain": domain, "air_range": attack_range, "type_flags": flags,
    }


def run_case(o, case):
    nuclear.setup(o, case)
    o.w(COUNTER + 3348 + 2, 19, "<B")
    slots = sorted(u["slot"] for u in case["units"])
    spots = sorted({u["at"] for u in case["units"]})
    case["stacks"] = [(t, sea.stack(o, t)) for t in spots]
    o.outcome, o.battle_calls, o.blast_calls, o.killed = -2, [], [], []
    move_result = o.call(sea.MOVE, 0, case["direction"], 3)
    assert len(o.battle_calls) <= 1
    assert all(call == (0, case["direction"], 1) for call in o.battle_calls)
    if o.outcome in (0, 1):
        assert o.battle_calls and o.blast_calls == [(1, *case["target"], 1)]
    else:
        assert not o.blast_calls
    block = nuclear.block(case)
    out = {
        "result": o.outcome, "popups": o.popups,
        "tiles": {t: o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 1, "<B") for t in block},
        "memory": {c: [o.r(nuclear.KNOWN + 0x200 * c + sea.stored(*t), "<B") for t in block] for c in range(8)},
        "words": {f"{a}>{b}": o.r(nuclear.ap.TREATY + 3348 * a + 4 * b, "<I")
                  for a in range(1, 4) for b in range(1, 4)},
        "attitudes": [o.r(nuclear.ATTITUDE + 3348 * a + b, "<B") for a in range(1, 4) for b in range(1, 4)],
        "sizes": [o.r(sea.CITIES + 92 * (air.CITY_SLOT + i) + 0x0B, "<B") for i in range(len(case["cities"]))],
        "alive": [int(o.r(air.UNITS + 40 * s + 0x1E, "<I") != 0) for s in slots],
        "fallout": o.r(nuclear.FALLOUT_COUNT, "<h"),
        "next": ((o.seed * 214013 + 2531011) >> 16) & 0x7FFF,
    }
    inputs, outputs = nuclear.encode(case, None, out).split(" -> ")
    extra = [case[k] for k in ("attack", "domain", "air_range", "type_flags", "variant", "sdi")]
    calls = ",".join(map(str, o.blast_calls[0])) if o.blast_calls else "-"
    killed = nuclear.joined(o.killed)
    returned = "stopped" if o.outcome == -1 else move_result
    return (f"{inputs} {' '.join(map(str, extra))} -> {outputs} "
            f"{returned} {calls} {o.draws} {killed} {o.r(COUNTER + 3348 + 2, '<B')}")


def build(binary):
    base = list(itertools.product(("open", "city", "sea", "coast"), ("none", "near", "far", "own"),
                                  (98, 99, 100, 127, 128, 255)))
    base.extend(("city", "target", attack) for attack in (98, 99, 100, 127, 128, 255))
    base.extend((target, sdi, attack, domain, reach, 0)
                for (target, sdi), (domain, reach), attack in itertools.product(
                    (("open", "none"), ("city", "target")), ((0, 0), (1, 0), (1, 2), (2, 0)), (98, 99)))
    base.extend((target, "none", 99, domain, reach, flags) for target, domain, reach, flags in (
        ("bomber", 1, 1, air.MISSILE), ("bomber", 1, 1, air.MISSILE | air.ATTACK_AIR),
        ("land-ocean", 0, 0, 0),
    ))
    o = Original(binary)
    lines = [run_case(o, context(i, *case)) for i, case in enumerate(base)]
    vectors = HEADER + "\n".join(lines) + "\n"
    counts = collections.Counter()
    for line in lines:
        left, right = line.split(" -> ")
        result = {"-2": "refused", "-1": "ordinary", "0": "intercepted", "1": "detonated"}[right.split()[0]]
        counts[f"{left.split()[-2]}:{result}"] += 1
    report = {
        "probe": "tools/battle_missile_check.py",
        "source": "native probe",
        "edition": "ToT 1.1 (civ2.bak, unpatched)",
        "binary_sha256": hashlib.sha256(binary).hexdigest(),
        "routines": {"move": "0x54c69b (flags 3)", "battle": "0x541425 (real = 1)",
                     "branch": "0x543829..0x543996", "blast": "0x540a13", "unit_kill": "0x56a8c2"},
        "contexts": len(lines),
        "counts": dict(sorted(counts.items())),
        "replaced": [
            "The nuclear and airlift harnesses' UI, sound, redraw and network helpers",
            "The inherited diplomatic yes/no check (answers allow) and CRT rand (its native recurrence and draw count)",
            "Additional battle window redraw and sound helpers 0x466686, 0x467850, 0x45a815, 0x45a4b0",
        ],
        "not_run": ["Ordinary combat after 0x54399b", "Multiplayer presentation", "Off-map cases"],
        "vectors_sha256": hashlib.sha256(vectors.encode()).hexdigest(),
    }
    return vectors, json.dumps(report, indent=2) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    vectors, report = build(binary)
    if args.check:
        if VECTORS.read_text() != vectors or REPORT.read_text() != report:
            raise SystemExit("Battle missile evidence differs")
        print("Battle missile evidence matches")
    else:
        VECTORS.write_text(vectors)
        REPORT.write_text(report)
        print(report, end="")


if __name__ == "__main__":
    main()
