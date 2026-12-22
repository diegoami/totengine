#!/usr/bin/env python3
"""The unit AI's direction loop, attack evaluation: `0x50ee31` from `0x51a01d` (and from `0x51a634`) to `0x51a62f`/`0x51a65a` (#114).

Entered at `0x51a01d` (a foreign stack that is a target, `tools/ai_hold_check.py`) or at `0x51a634` (a stack of the unit's own civ, `tools/ai_foe_check.py`) from a
sentinel frame with the neighbour tile `-0x17c`/`-0x70`, its owner `-0x74`, the stack unit `-0x50` and the locals the block reads; stops at `0x51a62f` (the tile's
score `-0x14` is set: the loop goes on at `0x51a76d`), at `0x51a65a` (the own-stack defense term was taken) or at `0x518c2f` (the tile is skipped). The defender
choice `0x53fa30`, the combat odds probe `0x541425(unit, dir, 0)` and the note lookup `0x479509` are the case's values, recorded (`def:`, `odds:`, `note:`); the capture
`0x4a7eb3` (`capture:`) and the AI's draws `0x554aa0` are recorded too; every other callee runs natively.

What it does: it takes the stack's defender; an air defender with fuel outside a city or airbase is skipped when no unit of the stack has flag `0x80`; a role-7 defender at the nearest
city is skipped by a civ with no larger `0x5f68bd` byte unless it has treaty bit `0x10` (a draw tells otherwise). The odds probe times the stack's cost sum plus one over the unit's cost
byte, tripled in a city, doubled for a role 2 unit against a role 4 defender, and then scaled by the unit's role (the flag `-0x44` halves it and needs attack above defense; role 0 doubles it
for the note, hit points, stack and flags; air-sea terms set `-0xa8`); a score above 6 (12 for barbarian owner 0) is worth four times itself (`-0x14`), otherwise a land role-0 unit with
`-0xf4` clear takes a fortified lone stack on a defensible tile with a draw of 0 (`0x4a7eb3(-0x50, civ)`, reported).
"""

import argparse
import hashlib
import json
import os
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ai_ring_common as rc  # noqa: E402
from ai_ring_gate_check import tally  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402

ENTRIES = (0x51A01D, 0x51A634)
STOPS = {0x51A62F: "51a62f", 0x51A65A: "51a65a", 0x518C2F: "518c2f"}
DEFENDER, ODDS, NOTE, CAPTURE = 0x53FA30, 0x541425, 0x479509, 0x4A7EB3


class Original(rc.Original):
    ENTRY = ENTRIES[0]
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        for address, hook in ((DEFENDER, self._defender), (ODDS, self._odds), (NOTE, self._note), (CAPTURE, self._capture)):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)

    def _defender(self, cpu, _address, _size, _):
        self.log.append(f"def:{self._arg(cpu, 1)}:{self._arg(cpu, 2)}")
        self._return(cpu, self.defender)

    def _odds(self, cpu, _address, _size, _):
        self.log.append(f"odds:{self._arg(cpu, 1)}:{self._arg(cpu, 2)}:{self._arg(cpu, 3)}")
        self._return(cpu, self.odds)

    def _note(self, cpu, _address, _size, _):
        self.log.append("note:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 6)))
        self._return(cpu, self.note)

    def _capture(self, cpu, _address, _size, _):
        self.log.append(f"capture:{self._arg(cpu, 1)}:{self._arg(cpu, 2)}")
        self._return(cpu, 0)


def random_case(rng, entry):
    case = rc.base_case(rng, ocean_share=0.2, edge=0.2, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    tids = sorted(au.UNIT_TYPES)
    tile = rng.choice(ring) if ring else here
    case["cities"] = [c for c in case["cities"] if c["at"] not in (here, tile)]
    owner = rng.choice((0, 0, rng.randrange(8), rng.randrange(8)))
    for _ in range(rng.choice((1, 1, 2, 3))):
        rc.add_unit(case, rng.choice(tids), owner if owner else rng.choice((0, 1)), tile)
    for _ in range(rng.choice((0, 0, 1))):
        rc.add_unit(case, rng.choice(tids), me, here)
    if rng.random() < 0.2:
        case["cities"].append({"at": tile, "owner": owner, "airport": False, "lifted": False, "flags": 0, "size": 3,
                               "routes": []})
    n = len(case["cities"])
    for t in case["roles"]:
        if rng.random() < 0.5:
            case["roles"][t] = rng.choice((0, 1, 2, 3, 4, 5, 6, 7, 0x15))
    if rng.random() < 0.5:
        case["terrain"][tile] = rng.randrange(0, 11)
    case["stats"] = {t: (rng.randrange(0, 9), rng.randrange(0, 9), rng.randrange(1, 12), rng.choice((0, 0, 3, 8, 0x10, 0x18, 0x80, 0x88)),
                         rng.choice((0, 0, 4)), rng.choice((0, 1, 1, 2))) for t in tids}
    case["entry"] = entry
    case["tile"] = tile
    case["tile_owner"] = owner
    case["role"] = rng.choice((0, 0, 0, 1, 2, 2, 3, 4, 5, 6, 7))
    case["f44"] = rng.choice((0, 0, 1))
    case["f4"] = rng.choice((0, 0, 0, 1))
    case["f144"] = rng.choice((0, 0, 0, 1, 2))
    case["f84"] = rng.choice((-1, 0, *range(1, n + 1)))
    case["f3c"] = rng.choice((case["f84"], case["f84"], -1, 0, *range(1, n + 1)))
    case["f104"] = rng.choice((9, 9, 1, 2))
    case["f10c"] = rng.randrange(0, 20)
    case["i"] = rng.randrange(0, 8)
    case["score"] = rng.randrange(-20, 30)
    case["fa8"] = rng.choice((0, 1))
    case["odds"] = rng.choice((0, 1, 2, 3, 5, 8, 20, 100, 0x3E7, 1000, rng.randrange(0, 600)))
    case["note"] = rng.choice((0, 0, 1))
    case["mask"] = rng.choice((0xFF, 0xFF, rng.randrange(256)))
    case["gflags"] = rng.choice((0, 0x10, 0x10, 0x20))
    case["civb"] = [rng.choice((0, 1, 2, 3, 5, 9, rng.randrange(256))) for _ in range(8)]
    case["words"] = case["words"]
    for _ in range(4):
        a_, b_ = rng.choice(sorted(case["words"]))
        case["words"][(a_, b_)] = rng.choice((0, 8, 0x10, 0x18, 0x2000, 4))
    case["tile_bits"] = rng.choice((0, 0, 0x40, 0x02, 0x42, 0x10, 0x20))
    case["damage"] = rng.choice((0, 0, 1, 5, 20, 60, 100, 150, 250))
    case["flags_def"] = rng.choice((0, 0, 0x2000, 0x2100, 0x80))
    case["orders_def"] = rng.choice((0xFF, 2, 2, 3))
    case["rand_seq"] = [rng.choice((0, 0, 1, 2, 3, rng.randrange(0, 12))) for _ in range(2)]
    if rng.random() < 0.35:
        # Aim at the capture: a land role-0 unit, a lone fortified stack on a defensible tile, a low score and the draw 0.
        case["role"] = 0
        case["f4"] = 0
        case["f144"] = rng.choice((0, 0, 0, 0, 1, 2))
        case["f44"] = 0
        case["odds"] = rng.choice((0, 0, 1))
        case["orders_def"] = 2
        case["tile_bits"] = rng.choice((0, 0x40))
        case["rand_seq"] = [rng.choice((0, 0, 0, 1))] * 2
        if rng.random() < 0.85:
            case["cities"] = [c for c in case["cities"] if c["at"] != tile]
        else:
            case["cities"].append({"at": tile, "owner": owner, "airport": False, "lifted": False, "flags": 0, "size": 3,
                                   "routes": []})
        if rng.random() < 0.4:
            # A role 7 defender at the unit's nearest city: both draws are asked (the diplomatic one, then the capture's).
            for u in case["units"]:
                if u["at"] == tile:
                    case["roles"][u["type"]] = 7
            case["f3c"] = case["f84"]
            case["civb"][case["tile_owner"]] = case["civb"][me] + rng.choice((1, 2, 5))
            case["civb"] = [min(255, v) for v in case["civb"]]
            case["rand_seq"] = [rng.choice((1, 2, 3)), 0]
    mates = [u for u in case["units"][1:] if u["at"] == here]
    if mates and all(u["slot"] != 0 for u in case["units"]) and rng.random() < 0.3:
        # A stack mate of the mover in slot 0 (the mover's stack is walked by the block).
        rc.move_to_low_slot(case, rng.choice(mates), 0)
    if entry == 0x51A01D and rng.random() < 0.04:
        # A barbarian stack whose score lands on either side of its threshold: unit costs that leave the odds unscaled.
        stack = [u for u in case["units"][1:] if u["at"] == tile]
        kinds = [t for t in tids if t != mover["type"]]
        for u in stack:
            u["type"] = rng.choice(kinds)
            u["owner"] = 0
        for u in stack:
            _a, d, _c, _f, _fuel, _dom = case["stats"][u["type"]]
            case["stats"][u["type"]] = (_a, d, 1, 0, 0, 0)
            case["roles"][u["type"]] = rng.choice((1, 3, 4))
        a_, d_, _c, f_, fuel_, dom_ = case["stats"][mover["type"]]
        case["stats"][mover["type"]] = (a_, d_, len(stack) + 1, f_, fuel_, dom_)
        case["cities"] = [c for c in case["cities"] if c["at"] != tile]
        case["f84"] = case["f3c"] = -1
        case["tile_owner"] = 0
        case["role"] = rng.choice((1, 3, 4, 5))
        case["f44"] = 0
        case["f104"] = 1
        case["gflags"] = 0
        case["odds"] = rng.choice((11, 11, 12))
    case["work"] = 0xFF
    case["orders"] = mover["orders"] = 0xFF
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    for c in case["cities"]:
        # The city lookup `0x57042e` needs an owner nibble on the city tile.
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    tile = case["tile"]
    off = sea.TILE_BASE + sea.stored(*tile) * 6
    if case["tile_bits"]:
        o.w(off + 1, o.r(off + 1, "<B") | case["tile_bits"], "<B")
    for t, (a, d, c, f, fuel, dom) in case["stats"].items():
        o.w(au.TYPES + 40 * t + 0x0C, a, "<B")
        o.w(au.TYPES + 40 * t + 0x0D, d, "<B")
        o.w(au.TYPES + 40 * t + 0x10, c, "<B")
        o.w(au.TYPES + 40 * t + 0x04, f, "<B")
        o.w(au.TYPES + 40 * t + 0x0B, fuel, "<B")
        o.w(au.TYPES + 40 * t + 0x09, dom, "<B")
    o.w(0x60765B, case["mask"], "<B")
    o.w(0x607638, (o.r(0x607638, "<H") & ~0x30) | case["gflags"], "<H")
    for t in range(8):
        o.w(0x5F68BD + 3348 * t, case["civb"][t], "<B")
    head = -1
    slots = []
    for u in case["units"]:
        if u["at"] == tile:
            if head < 0:
                cur = u["slot"]
                while o.r(au.UNITS + 40 * cur + 0x1A, "<h") >= 0 and o.r(au.UNITS + 40 * cur + 0x1A, "<h") != cur:
                    cur = o.r(au.UNITS + 40 * cur + 0x1A, "<h")
                head = cur
            slots.append(u["slot"])
    o.defender = case.get("defender_slot", head)
    if slots:
        o.defender = slots[case["i"] % len(slots)]
    if o.defender >= 0:
        o.w(au.UNITS + 40 * o.defender + 0x06, case["flags_def"], "<H")
        o.w(au.UNITS + 40 * o.defender + 0x11, case["orders_def"], "<B")
    if o.defender >= 0:
        o.w(au.UNITS + 40 * o.defender + 0x0C, case["damage"], "<B")
    o.odds = case["odds"]
    o.note = case["note"]
    o.rand_seq = case["rand_seq"]
    # The defender's hit points as the scenario reads them (flag `0x10` set), whatever the case's flag word.
    word = o.r(0x607638, "<H")
    o.w(0x607638, word | 0x10, "<H")
    hp_a = o.call(0x568D14, o.defender) if o.defender >= 0 else 0
    hp_b = o.call(0x568D3E, o.defender) if o.defender >= 0 else 0
    o.w(0x607638, word, "<H")
    t0 = o.r(0x5D11F0 + 24 * (o.r(off, "<B") & 15), "<b")
    t1 = o.r(0x5D11F1 + 24 * (o.r(off, "<B") & 15), "<b")
    kinds = sorted({u["type"] for u in case["units"]})
    stats = "+".join(
        f"{t}:{o.r(au.TYPES + 40 * t + 0x0C, '<b')}:{o.r(au.TYPES + 40 * t + 0x0D, '<b')}:{o.r(au.TYPES + 40 * t + 0x10, '<b')}:"
        f"{o.r(au.TYPES + 40 * t + 0x04, '<B')}:{o.r(au.TYPES + 40 * t + 0x0B, '<b')}:{o.r(au.TYPES + 40 * t + 0x09, '<b')}"
        for t in kinds)
    locals_ = {0x17C: tile[0], 0x70: tile[1], 0x74: case["tile_owner"], 0x50: head, 0xE0: case["role"], 0x44: case["f44"],
               0xF4: case["f4"], 0x144: case["f144"], 0x84: case["f84"], 0x3C: case["f3c"], 0x104: case["f104"],
               0x10C: case["f10c"], 0x5C: case["i"], 0x14: case["score"], 0xA8: case["fa8"], 0x164: o.r(off, "<B") & 15,
               0x168: mover["slot"], 0x180: me, 0xD0: mover["at"][0], 0xE4: mover["at"][1]}
    positions = rc.stack_positions(o, case)
    o.ENTRY = case["entry"]
    stop = o.run_part(locals_)
    hd = (f"{case['entry']:x},{case['role']},{case['f44']},{case['f4']},{case['f144']},{case['f84']},{case['f3c']},"
          f"{case['f104']},{case['f10c']},{case['i']},{case['score']},{case['fa8']},{tile[0]},{tile[1]},{case['tile_owner']},"
          f"{head},{o.defender},0x{case['mask']:x},0x{case['gflags']:x},{hp_a},{hp_b},{t0},{t1},{case['odds']},{case['note']},"
          f"{case['humans']}")
    env = "/".join(map(str, case["civb"])) + "," + f"0x{case['flags_def']:x},{case['orders_def']}"
    line = " ".join(map(str, [
        hd, rc.enc_cities(case), rc.enc_units(case, positions), rc.enc_tiles(o), rc.enc_words(case), rc.enc_types(case),
        stats, env, "/".join(map(str, case["rand_seq"])), "->", stop, rc.enc_frame(o), "+".join(o.log) or "-"]))
    return line, stop


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5983)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-strike.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-strike-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    slot0: dict[str, int] = {}
    lines = []
    for _ in range(args.count):
        case = random_case(rng, ENTRIES[1 if len(lines) % 5 == 4 else 0])
        tally(slot0, case)
        line, stop = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_strike_check.py",
        "entries": [hex(e) for e in ENTRIES],
        "stops": stops,
        "count": args.count,
        "seed": args.seed,
        "slot0": dict(sorted(slot0.items())),
        "vectors_sha256": hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text("\n".join(lines) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "vectors_sha256"}))
    print("sha256", report["vectors_sha256"][:16], "…")


if __name__ == "__main__":
    main()
