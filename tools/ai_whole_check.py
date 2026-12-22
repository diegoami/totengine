#!/usr/bin/env python3
"""The unit AI's role-`0x15` settler block and generic role code run in sequence: `0x50ee31` from `0x517c24` to its return (track D, #114).

The block probes each enter the unpatched `civ2.bak` from their own sentinel frame. This one enters once, at `0x517c24`, from a
sentinel frame holding only the locals the preceding section writes, and lets the original run on by itself: the role-`0x15` settler block, the go-to, role-1 and
join-city blocks, the walk set-up, the whole direction loop, the pick, the apply block and the finishing block, up to the epilogue
`0x51b2ba` (or the exit `0x5125a8` out of the range). The composed Rust driver (`engine::ai_ferry::compose`) replays the same
context with its block kernels chained; each vector holds the context, the callees' answers in call order, and the outcome: the
block entries in order, every frame local written (final values), the unit record, the city sizes, the answer in `eax` and the calls.

The callees are stubbed and recorded as the block probes do: the plan-note clear `0x4792e5`, the remover `0x56c652`, the city
refresh `0x4ee094`, the defender `0x53fa30` (it answers a member of the asked stack; the real chooser
answers -1 only for an ocean tile whose stack holds no sea or air unit, where the original then reads the record before the table), the odds `0x541425`, the note `0x479509`, the
capture `0x4a7eb3` and the AI's draws `0x554aa0`. The go-to `0x505b1f` and the spend `0x56cddc` run natively and are logged.
The vectors hold synthetic maps and numbers only.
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
import ai_ring_common as rc  # noqa: E402
import air_units_check as au  # noqa: E402
import sea_transport_check as sea  # noqa: E402
from unicorn.x86_const import UC_X86_REG_EAX  # noqa: E402

ENTRY = 0x517C24
STOPS = {0x51B2BA: "51b2ba", 0x5125A8: "5125a8"}
# The entry address of every composed block, in the order of the code.
BLOCKS = (0x517C24, 0x518349, 0x518588, 0x51890D, 0x518A71, 0x518C32, 0x518E9B, 0x519484, 0x519547, 0x519949, 0x519B27, 0x519CC9,
          0x51A01D, 0x51A634, 0x51A65F, 0x51A76D, 0x51A820, 0x51AADE, 0x51ABEC, 0x51ACA2, 0x51ADD9)
REQUEST, REMOVE, REFRESH = 0x4792E5, 0x56C652, 0x4EE094
DEFENDER, ODDS, NOTE, CAPTURE = 0x53FA30, 0x541425, 0x479509, 0x4A7EB3
MOVE_BYTE, MOVES, ALLOWANCE = 0x5F5EB8, 0x568F99, 0x568DA2
STRIDE = 3348
TECHS = 0x5F6900


def signed(value):
    value &= 0xFFFFFFFF
    return value - (1 << 32) if value >= 1 << 31 else value


class Original(rc.Original):
    ENTRY = ENTRY
    STOPS = STOPS

    def __init__(self, binary):
        super().__init__(binary)
        from unicorn import UC_HOOK_CODE
        self.trace = []
        self.answers = {}
        for address, hook in ((REQUEST, self._request), (REMOVE, self._remove), (REFRESH, self._refresh),
                              (DEFENDER, self._defender), (ODDS, self._odds), (NOTE, self._note), (CAPTURE, self._capture)):
            self.cpu.hook_add(UC_HOOK_CODE, hook, begin=address, end=address)
        for address in BLOCKS:
            self.cpu.hook_add(UC_HOOK_CODE, self._block, begin=address, end=address)

    def _block(self, _cpu, address, _size, _):
        self.trace.append(address)

    def _request(self, cpu, _address, _size, _):
        self.log.append("req:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 6)))
        self._return(cpu, 0)

    def _remove(self, cpu, _address, _size, _):
        self.log.append(f"rm:{self._arg(cpu, 1)}:{self._arg(cpu, 2)}")
        self._return(cpu, 0)

    def _refresh(self, cpu, _address, _size, _):
        # A `thiscall` with one argument the callee pops.
        self.log.append(f"refresh:{self._arg(cpu, 1)}")
        self._return(cpu, 0, 4)

    def _stack(self, unit):
        """The stack of `unit`, head first, from the original's links."""
        cur, seen = unit, set()
        while cur >= 0 and cur not in seen:
            seen.add(cur)
            p = self.r(au.UNITS + 40 * cur + 0x1A, "<h")
            if p < 0 or p == cur:
                break
            cur = p
        members, seen = [], set()
        while cur >= 0 and cur not in seen and len(seen) <= au.SLOTS:
            seen.add(cur)
            members.append(cur)
            cur = self.r(au.UNITS + 40 * cur + 0x1C, "<h")
        return members

    def _answer(self, name):
        seq, given = self.seqs[name], self.answers[name]
        value = seq[len(given) % len(seq)]
        return value

    def _defender(self, cpu, _address, _size, _):
        head, unit = self._arg(cpu, 1), self._arg(cpu, 2)
        self.log.append(f"def:{head}:{unit}")
        pick = self._answer("defenders")
        members = self._stack(head) if head >= 0 else []
        value = members[pick % len(members)] if members else -1
        self.answers["defenders"].append(value)
        self._return(cpu, value)

    def _odds(self, cpu, _address, _size, _):
        self.log.append(f"odds:{self._arg(cpu, 1)}:{self._arg(cpu, 2)}:{self._arg(cpu, 3)}")
        value = self._answer("odds")
        self.answers["odds"].append(value)
        self._return(cpu, value)

    def _note(self, cpu, _address, _size, _):
        self.log.append("note:" + ":".join(str(self._arg(cpu, n)) for n in range(1, 6)))
        value = self._answer("notes")
        self.answers["notes"].append(value)
        self._return(cpu, value)

    def _capture(self, cpu, _address, _size, _):
        self.log.append(f"capture:{self._arg(cpu, 1)}:{self._arg(cpu, 2)}")
        self._return(cpu, 0)

    def run_part(self, locals_):
        self.trace = []
        self.answers = {"defenders": [], "odds": [], "notes": []}
        return super().run_part(locals_)


def random_case(rng):
    case = rc.base_case(rng, ocean_share=rng.choice((0.0, 0.1, 0.3, 0.6)), edge=0.25, slot0_rate=0.25)
    mover = case["units"][0]
    me = mover["owner"]
    here = mover["at"]
    tids = sorted(au.UNIT_TYPES)
    ring = [t for t in rc.neighbours(here) if t in case["terrain"]]
    case["cities"] = [c for c in case["cities"] if c["at"] not in ring and c["at"] != here]

    def city(at, owner):
        case["cities"].append({"at": at, "owner": owner, "airport": False, "lifted": False, "flags": 0,
                               "size": rng.choice((1, 3, 8, 9, 10, 12)), "routes": []})

    if rng.random() < 0.25:
        city(here, rng.choice((me, me, me, rng.randrange(8))))
    for _ in range(rng.choice((0, 0, 1, 2))):
        rc.add_unit(case, rng.choice(tids), me, here)
    taken = {c["at"] for c in case["cities"]}
    crowd = rng.choice((0.15, 0.3, 0.45, 0.6))
    for t in ring:
        if t in taken:
            continue
        if rng.random() < 0.12:
            city(t, rng.choice((me, rng.randrange(8), rng.randrange(8))))
            taken.add(t)
        if rng.random() < crowd:
            owner = rng.choice((me, 0, rng.randrange(8), rng.randrange(8), rng.randrange(8)))
            for _ in range(rng.choice((1, 1, 1, 2, 3))):
                rc.add_unit(case, rng.choice(tids), owner, t)
        if rng.random() < 0.3:
            case["terrain"][t] = rng.randrange(0, 11)
    far = [t for t in sea.tiles_on_map() if t not in ring and t != here and t not in taken]
    for _ in range(rng.choice((0, 0, 1, 3))):
        rc.add_unit(case, rng.choice(tids), rng.randrange(8), rng.choice(far))
    n = len(case["cities"])

    for t in case["roles"]:
        if rng.random() < 0.6:
            case["roles"][t] = rng.choice((0, 0, 1, 1, 2, 4, 5, 6, 6, 7, 0x15, 3))
    if rng.random() < 0.3:
        case["roles"][mover["type"]] = 1

    # The types' bytes: attack, defense, cost, flags, range, domain, hold.
    case["stats"] = {t: (rng.randrange(0, 9), rng.randrange(0, 9), rng.randrange(1, 12),
                         rng.choice((0, 0, 3, 4, 8, 0x10, 0x18, 0x80, 0x88)), rng.choice((0, 0, 1, 4)),
                         rng.choice((0, 0, 0, 1, 2)), rng.choice((0, 0, 1, 3)))
                     for t in sorted(set(tids) | {9})}
    case["unit_flags"] = {u["slot"]: rng.choice((0, 0, 0x100, 0x2000, 0x2100, 0x80)) for u in case["units"]}
    for u in case["units"][1:]:
        u["orders"] = rng.choice((0xFF, 0xFF, 2, 2, 0x0C, 3))
        u["damage"] = rng.choice((0, 0, 0, 1, 3, 6, 10))
    case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 0xFF, 0xFF, 0x0C, 0x0C, 1, 2, 3, 0x10))
    case["mission"] = rng.choice((0, 0, 0x33, 0x41))
    case["work"] = 0xFF
    mover["spent"] = rng.choice((0, 0, 0, 1, 2, 3, 6, 9, 20))
    case["b0b"] = rng.choice((0, 0, 0xFF, 1, 5))
    case["step"] = rng.choice((0xFF, 0xFF, 0, 1, 2, 3, 4, 5, 6, 7))
    tiles = list(sea.tiles_on_map())
    case["goto"] = rng.choice((here, *ring, *ring, tuple(rng.choice(tiles)), (-1, -1)))

    # Tile bytes: improvement bits, the claim (quality bits) and what each civ has seen.
    case["bits"] = {t: rng.choice((0, 0, 0, 0x40, 0x02, 0x42, 0x10, 0x04, 0x01, 0x41, 0x43, 0x80, 0x20))
                    for t in ring + [here] if rng.random() < 0.5}
    case["quality"] = {t: rng.randrange(8) for t in ring + [here] if rng.random() < 0.25}
    case["vis"] = rng.choice((0.2, 0.5, 0.8))
    case["vis_bytes"] = {t: sum(1 << c for c in range(8) if rng.random() < case["vis"]) for t in tiles}

    case["flat"] = int(rng.random() < 0.15)
    case["gflags"] = rng.choice((0, 0x10, 0x10, 0x20))
    case["game"] = rng.choice((0, 0, 0x80, 0x1000))
    case["option"] = rng.choice((0, 0, 8, 0x8000, 0x7FF7))
    case["present"] = rng.choice((0xFF, 0xFF, 0xFE, rng.randrange(256)))
    case["b658"] = rng.choice((0, 2, 3, 5))
    case["b652"] = rng.choice((0, 1, 2))
    case["w31bc"] = rng.choice((0, 1, 7))
    case["hut_mask"] = rng.choice((0, 1, 1))
    case["seed16"] = rng.randrange(0x10000)
    case["move"] = rng.choice((1, 2, 3, 3, 4, 6))
    case["rep"] = [rng.choice((0, 0, 5, 7, 10, 20, 100, 255)) for _ in range(8)]
    case["pair"] = [rng.choice((0, 0, -3, 3, 5, 10, 20, rng.randrange(-128, 128))) for _ in range(8)]
    case["att"] = [rng.choice((0, 10, 30, 49, 50, 51, 75, 100)) for _ in range(64)]
    case["civb"] = [rng.choice((0, 1, 2, 3, 5, 9, rng.randrange(256))) for _ in range(8)]
    case["t2"] = [rng.choice((0, 1, 2, -1, 3, -3, 5)) for _ in range(16)]
    case["rand_seq"] = [rng.choice((0, 0, 1, 2, 3, 4, rng.randrange(20))) for _ in range(48)]
    case["defender_seq"] = [rng.randrange(0, 9) for _ in range(9)]
    case["odds_seq"] = [rng.choice((0, 1, 2, 3, 5, 8, 20, 100, 1000, rng.randrange(0, 600))) for _ in range(9)]
    case["note_seq"] = [rng.choice((0, 0, 1)) for _ in range(9)]

    # The locals the preceding section leaves.
    f104 = rng.choice((9, 9, *tids))
    f38 = rng.choice((0, 0, 0, 1, 2, 3, 4))
    f3c = rng.choice((-1, 0, *range(1, n + 1), *range(1, n + 1)))
    f150 = rng.choice((0, 0, 0, 1))
    if f150 and f38 == 0 and f3c < 0:
        # The join block would read the byte before the city table.
        f3c = rng.choice((0, *range(1, n + 1)))
    f84 = rng.choice((-1, 0, f3c, *range(1, n + 1), *range(1, n + 1)))
    fc = rng.randrange(0, 6)
    case["counts"] = [rng.choice((0, 0, 1, 5, 30, 200)) for _ in range(8)]
    case["limit"] = max(-32768, min(32767, rng.choice((case["counts"][me] * 8 - 9, case["counts"][me] * 8,
                                                       case["counts"][me] * 8 + 8, rng.randrange(0, 2040)))))
    case["mark"] = rng.choice((0, 0x10, 0x01, 0x11, rng.randrange(256)))
    case["frame"] = {
        0x168: mover["slot"], 0x180: me, 0xD0: here[0], 0xE4: here[1],
        0xE0: rng.choice((0, 0, 0, 1, 1, 1, 2, 2, 3, 4, 4, 5, 6, 6, 7, 0x15)),
        0x128: rng.choice((0, 0, 0, 0, 0, 1)), 0x90: rng.choice((0, 0, 1)), 0xA0: rng.choice((0, 0, 0, 0, 1)),
        0x7C: rng.choice((10, 10, 3, 0, rng.randrange(0, 13))), 0x38: f38, 0x158: rng.choice((0, 1, 1)),
        0x84: f84, 0x3C: f3c, 0x178: rng.choice((0, 1, 2, 3, 3, 4, 5, 8)), 0xF0: rng.choice((0, 0, 1)),
        0xB8: rng.choice((0, 0, 1)), 0x104: f104, 0x150: f150, 0xFC: fc,
        0x54: fc if rng.random() < 0.6 else rng.randrange(0, 40), 0xF4: rng.choice((0, 0, 0, 1, 2, 5)),
        0x9C: rng.choice((0, 0, 2, 8, 10, 0x40, 1)), 0x144: rng.choice((0, 0, 0, 0, 1, 2, 2)),
        0x154: rng.choice((0, 0, 0, 0, 1)), 0x44: rng.choice((0, 0, 0, 1)), 0x10C: rng.randrange(0, 20),
        0x12C: rng.choice((0, 0, 1)), 0xB0: rng.choice((0, 0, 0, 1)), 0x8C: rng.choice((0, 0, 1)), 0xA8: rng.choice((0, 0, 1, 2)),
        0x118: rng.choice((0, 1)), 0x60: rng.choice((0, 1, 2)), 0xE8: rng.choice((0, 1, -1)),
    }
    if rng.random() < 0.06:
        # The way out to the sea-domain pass: a role 4 unit on go-to orders with a mate, one step from a tile another civ holds.
        t = rng.choice(ring)
        if t not in {c["at"] for c in case["cities"]} and not any(u["at"] == t for u in case["units"]):
            city(t, 1 + me % 7)
            case["quality"].pop(t, None)
        case["goto"] = t
        case["orders"] = mover["orders"] = 0x0C
        mate = rc.add_unit(case, rng.choice(tids), me, here)
        if mate is not None:
            case["unit_flags"][mate] = 0
            case["units"][-1]["orders"] = 0xFF
        case["frame"].update({0xE0: 4, 0x128: 0, 0x90: rng.choice((0, 0, 1))})
    focus = rng.random()
    if focus < 0.08:
        # The role-1 want mask: a lone role 1 unit whose nearest city is its home or one near the reputation threshold.
        case["units"] = [u for u in case["units"] if u is mover or u["at"] != here]
        case["placement"] = [u["slot"] for u in case["units"]]
        case["roles"][mover["type"]] = 1
        if n:
            near = rng.randrange(1, n + 1)
            owner = case["cities"][near - 1]["owner"]
            case["rep"][owner] = max(0, min(255, case["pair"][owner] + 6 + rng.choice((0, 1))))
            case["words"][(me, owner)] = rng.choice((0, 0x4, 0x8))
            case["frame"].update({0x84: near, 0x3C: rng.choice((near, -1 if not case["frame"][0x150] else near, 0)),
                                  0x178: rng.choice((0, 1, 3, 5, 8))})
        case["orders"] = mover["orders"] = 0xFF
        case["frame"].update({0xE0: 1, 0x7C: 3, 0xA0: 0, 0x128: 0, 0x158: 1})
    elif focus < 0.16:
        # Empty cities of other civs beside the unit, under a treaty a low reputation keeps and a high one breaks.
        for t in rng.sample(ring, min(3, len(ring))):
            if t not in {c["at"] for c in case["cities"]} and not any(u["at"] == t for u in case["units"]):
                owner = 1 + (me + rng.randrange(6)) % 7
                city(t, owner)
                case["terrain"][t] = 2
                case["words"][(me, owner)] = rng.choice((0x14, 0x12, 0x1C, 0x04))
                case["rep"][owner] = rng.choice((5, 7, 10, 100))
        case["orders"] = mover["orders"] = 0xFF
    elif focus < 0.26:
        # The capture of a fortified lone stack: a role 0 unit with no odds against it.
        for t in ring:
            if t in {c["at"] for c in case["cities"]} or any(u["at"] == t for u in case["units"]):
                continue
            unit = rc.add_unit(case, rng.choice(tids), 1 + me % 7, t)
            if unit is None:
                break
            case["unit_flags"][unit] = rng.choice((0, 0, 0x2000))
            case["units"][-1]["orders"] = rng.choice((2, 2, 0xFF))
            case["terrain"][t] = 2
            case["bits"][t] = 0x40
        case["odds_seq"] = [0] * 9
        case["rand_seq"] = [rng.choice((0, 0, 0, 1)) for _ in range(48)]
        case["orders"] = mover["orders"] = 0xFF
        case["frame"].update({0xE0: 0, 0xF4: 0, 0x128: 0, 0x154: 0, 0x144: rng.choice((0, 0, 1)), 0x158: 0})
    elif focus < 0.31:
        # The arrival at the go-to's own tile: a role 2 type with movement spent, with or without a role 4 mate.
        case["roles"][mover["type"]] = 2
        mate = rc.add_unit(case, rng.choice([t for t in tids if t != mover["type"]]), me, here)
        if mate is not None:
            case["unit_flags"][mate] = 0
            case["units"][-1]["orders"] = 0xFF
            if rng.random() < 0.5:
                case["roles"][case["units"][-1]["type"]] = 4
        case["goto"] = here
        case["orders"] = mover["orders"] = 0x0C
        mover["spent"] = rng.choice((1, 2, 3, 6))
    elif focus < 0.36:
        # A role 4 unit on go-to orders that reaches the walk set-up (`-0x128` set leaves the go-to block alone).
        mate = rc.add_unit(case, rng.choice(tids), me, here)
        if mate is not None:
            case["unit_flags"][mate] = 0
            case["units"][-1]["orders"] = 0xFF
        case["orders"] = mover["orders"] = 0x0C
        case["frame"].update({0xE0: 4, 0x128: 1, 0x38: rng.choice((0, 1, 2)), 0xA0: 0})
    elif focus < 0.42:
        # The stack capture: lone stacks under a treaty, no present civ holding a city on the landmass.
        owner = 1 + me % 7
        for t in ring:
            if t not in {c["at"] for c in case["cities"]} and not any(u["at"] == t for u in case["units"]):
                unit = rc.add_unit(case, rng.choice(tids), owner, t)
                if unit is None:
                    break
                case["unit_flags"][unit] = 0
                case["units"][-1]["orders"] = rng.choice((2, 0xFF))
                case["terrain"][t] = 2
        case["words"][(me, owner)] = rng.choice((0x2, 0x4))
        case["counts"] = [rng.choice((0, 0, 0, 0, 0, 0, 0, 1)) for _ in range(8)]
        case["present"] = 0xFF
        case["b658"] = 3
        case["rand_seq"] = [rng.choice((0, 0, 0, 1)) for _ in range(48)]
        case["orders"] = mover["orders"] = 0xFF
        role = rng.choice((0, 6))
        f3c = case["frame"][0x3C]
        case["frame"].update({0xE0: role, 0xF4: 0, 0x128: 0, 0x154: 0, 0x144: 0, 0x158: 0, 0x84: f3c, 0x150: 0})
    case["rivers"] = [t for t in tiles if rng.random() < 0.15]
    case["techs"] = [(rng.choice((0, 0x80, 0xFF, 0x7F)), rng.choice((0, 0x08, 0x40, 0x48, 0xFF))) for _ in range(8)]
    case["work_bytes"] = [(rng.choice((-1, 0, 0, 1, 2, 5, 10)), rng.choice((-1, 0, 0, 1, 2, 5, 10))) for _ in range(11)]
    live = len(case["cities"])
    mover["home"] = rng.choice((0xFF, 0xFF, 0, 1, live, live + 1, 0x80, 0xFE))
    if rng.random() < 0.2:
        # The settler block with its gates open: a land tile, its own city a step or so away, work around it.
        case["orders"] = mover["orders"] = rng.choice((0xFF, 0xFF, 3))
        case["terrain"][here] = rng.choice((0, 2, 2, 4))
        free = [t for t in ring if t not in {c["at"] for c in case["cities"]} and not any(u["at"] == t for u in case["units"])]
        if free:
            at = rng.choice(free)
            city(at, me)
            case["terrain"][at] = 2
            own = len(case["cities"])
        else:
            own = case["frame"][0x3C]
        mover["home"] = rng.choice((0xFF, 0xFF, 0xFF, own if own >= 0 else 0xFF))
        base = case["cities"][own - 1]["at"] if 0 < own <= len(case["cities"]) else here
        for t in tiles:
            if abs(t[0] - base[0]) <= 3 and abs(t[1] - base[1]) <= 3 and rng.random() < 0.6:
                case["bits"][t] = rng.choice((0, 0x04, 0x08, 0x10, 0x14, 0x20, 0x30, 0x80, 0x82, 0xC0, 0x02))
                case["terrain"][t] = case["terrain"][t] if t == here else rng.choice((0, 2, 2, 4, 5, au.OCEAN))
        case["bits"][here] = rng.choice((0, 0x10, 0x14, 0x30, 0x04, 0x08, 0x20, 0x80, 0x82))
        case["frame"].update({0xE0: 0x15, 0x128: 0, 0xB0: 0, 0x38: rng.choice((1, 2, 2, 3, 4, 6)), 0x3C: own,
                              0x158: rng.choice((0, 0, 1)), 0x7C: case["terrain"][here], 0x150: 0,
                              0xFC: case["landmass_map"][base] if rng.random() < 0.8 else rng.randrange(0, 6)})
    # A stack mate, on the mover's tile or a neighbour, in slot 0 (head or not, as the placement links them).
    others = [u for u in case["units"][1:] if u["at"] == here or u["at"] in ring]
    if others and rng.random() < 0.2 and all(u["slot"] != 0 for u in case["units"]):
        unit = rng.choice(others)
        flags = case["unit_flags"].pop(unit["slot"])
        rc.move_to_low_slot(case, unit, 0)
        case["unit_flags"][0] = flags
    return case


def run_case(o, case):
    rc.run_setup(o, case)
    mover = case["units"][0]
    me = mover["owner"]
    base = au.UNITS + 40 * mover["slot"]
    for c in case["cities"]:
        # The city lookup `0x57042e` needs an owner nibble on the city tile.
        o.w(sea.TILE_BASE + sea.stored(*c["at"]) * 6 + 5, c["owner"] << 4, "<B")
    for t, byte in case["vis_bytes"].items():
        off = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(off + 4, byte, "<B")
        if t in case["bits"]:
            o.w(off + 1, o.r(off + 1, "<B") | case["bits"][t], "<B")
        if t in case["quality"]:
            o.w(off + 2, (case["quality"][t] << 5) | 0x0B, "<B")
    for t in case["rivers"]:
        off = sea.TILE_BASE + sea.stored(*t) * 6
        o.w(off, o.r(off, "<B") | 0x80, "<B")
    for civ in range(8):
        o.w(TECHS + STRIDE * civ, case["techs"][civ][0], "<B")
        o.w(TECHS + STRIDE * civ + 8, case["techs"][civ][1], "<B")
    for terr, (c, d) in enumerate(case["work_bytes"]):
        o.w(0x5D11F0 + 24 * terr + 0x0C, c, "<b")
        o.w(0x5D11F0 + 24 * terr + 0x0D, d, "<b")
    for t, (a, d, c, f, fuel, dom, hold) in case["stats"].items():
        record = au.TYPES + 40 * t
        for offset, value in ((0x0C, a), (0x0D, d), (0x10, c), (0x04, f), (0x0B, fuel), (0x09, dom), (0x11, hold)):
            o.w(record + offset, value, "<B")
    for u in case["units"]:
        o.w(au.UNITS + 40 * u["slot"] + 0x06, case["unit_flags"][u["slot"]], "<H")
    o.w(base + 0x0A, mover["spent"], "<B")
    o.w(base + 0x0B, case["b0b"], "<B")
    o.w(base + 0x0D, case["step"], "<B")
    for k in range(16):
        o.w(0x5D11F2 + 24 * k, case["t2"][k] & 0xFF, "<B")
    for a in range(8):
        o.w(0x5F68C6 + STRIDE * a, case["rep"][a], "<B")
        o.w(0x5F68BD + STRIDE * a, case["civb"][a], "<B")
        o.w(0x5F68F0 + STRIDE * me + a, case["pair"][a] & 0xFF, "<B")
        o.w(0x5F6E70 + STRIDE * a + case["frame"][0xFC], case["counts"][a], "<B")
        for b in range(8):
            o.w(0x5F68E8 + STRIDE * a + b, case["att"][8 * a + b], "<B")
    o.w(0x60765B, case["present"], "<B")
    o.w(0x607658, case["b658"], "<B")
    o.w(0x607652, case["b652"], "<B")
    o.w(0x6031BC, case["w31bc"], "<H")
    o.w(0x5F5ED6, case["hut_mask"], "<B")
    o.w(0x6705A8, case["seed16"], "<H")
    rules_word = (o.r(0x607638, "<H") & ~0x8030) | case["gflags"] | (0x8000 if case["flat"] else 0)
    o.w(0x607640, case["game"], "<H")
    o.w(0x5F5E50, case["option"], "<H")
    o.w(0x61BCAA + 40 * case["frame"][0xFC], case["limit"], "<h")
    o.w(0x5F7170 + STRIDE * me + case["frame"][0xFC], case["mark"], "<B")
    o.w(MOVE_BYTE, case["move"], "<B")
    # The defenders' hit points as the scenario reads them (flag `0x10` set), then the case's flag word.
    o.w(0x607638, rules_word | 0x10, "<H")
    hit = {u["slot"]: (signed(o.call(0x568D14, u["slot"])), signed(o.call(0x568D3E, u["slot"]))) for u in case["units"]}
    o.w(0x607638, rules_word, "<H")
    f3c = case["frame"][0x3C]
    water = signed(o.call(0x4359F9, f3c, 0, 0))
    moves = signed(o.call(MOVES, mover["slot"]))
    allowance = o.call(ALLOWANCE, mover["slot"]) & 0xFF

    positions = rc.stack_positions(o, case)
    units = rc.enc_units(case, positions)
    tiles = rc.enc_tiles(o)
    terrain = ",".join("/".join(f"{o.r(base_ + 24 * k, '<B'):x}" for k in range(16))
                       for base_ in (0x5D11F0, 0x5D11F1, 0x5D11F2))
    quality = ",".join(str(o.r(sea.TILE_BASE + sea.stored(*t) * 6 + 2, "<B") >> 5) for t in sea.tiles_on_map())
    vis = ",".join(f"{case['vis_bytes'][t]:02x}" for t in sea.tiles_on_map())
    kinds = sorted({u["type"] for u in case["units"]})
    types = rc.j(f"{t}:{case['advanced'][t]:x}:{case['roles'][t]:x}:{case['stats'][t][6]:x}:"
                 f"{case['stats'][t][0]}:{case['stats'][t][2]}" for t in kinds)
    types += ";" + ",".join(f"{case['landing'][t]:x}" for t in range(16))
    record = [case["unit_flags"][mover["slot"]], mover["spent"], case["b0b"], case["step"], case["mission"], *case["goto"]]

    o.seqs = {"defenders": case["defender_seq"], "odds": case["odds_seq"], "notes": case["note_seq"]}
    o.rand_seq = case["rand_seq"]
    stop = o.run_part(case["frame"])
    eax = signed(o.cpu.reg_read(UC_X86_REG_EAX))

    env = {
        "humans": case["humans"], "rules": rules_word, "seed": case["seed16"], "huts": case["hut_mask"] & 1,
        "attitudes": "/".join(map(str, case["att"])),
        "types": "+".join(f"{t}:{a}:{d}:{c}:{f}:{fuel}:{dom}:{hold}"
                          for t, (a, d, c, f, fuel, dom, hold) in sorted(case["stats"].items())),
        "units": "+".join(f"{u['slot']}:{case['unit_flags'][u['slot']]}:{hit[u['slot']][0]}:{hit[u['slot']][1]}"
                          for u in case["units"]),
        "terrain": terrain, "rep": "/".join(map(str, case["rep"])), "pair": "/".join(map(str, case["pair"])),
        "present": case["present"], "b658": case["b658"], "counts": "/".join(map(str, case["counts"])),
        "civb": "/".join(map(str, case["civb"])), "limit": case["limit"], "mark": case["mark"], "game": case["game"],
        "option": case["option"], "b652": case["b652"], "w31bc": case["w31bc"], "water": water, "move": case["move"],
        "moves": moves, "allowance": allowance, "domain": case["stats"][mover["type"]][5],
        "rolebyte": case["roles"][mover["type"]], "rand": "/".join(map(str, case["rand_seq"])),
        "defenders": "/".join(map(str, o.answers["defenders"])) or "-",
        "odds": "/".join(map(str, o.answers["odds"])) or "-", "notes": "/".join(map(str, o.answers["notes"])) or "-",
        "record": "/".join(map(str, record)),
        "rivers": "/".join(str(i) for i, t in enumerate(sea.tiles_on_map()) if t in set(case["rivers"])) or "-",
        "techs": "/".join(f"{a}:{b}" for a, b in case["techs"]),
        "work": "/".join(f"{c}:{d}" for c, d in case["work_bytes"]),
        "frame": rc.j(f"{off:x}={value & 0xFFFFFFFF:x}" for off, value in sorted(case["frame"].items())),
    }
    trace = [*o.trace, int(stop, 16)]
    after = "/".join(map(str, (
        o.r(base + 0x11, "<B"), o.r(base + 0x0E, "<B"), o.r(base + 0x06, "<H"), o.r(base + 0x0A, "<B"),
        o.r(base + 0x0D, "<B"), o.r(base + 0x14, "<h"), o.r(base + 0x16, "<h"))))
    sizes = "/".join(str(o.r(sea.CITIES + 92 * (1 + i) + 0x0B, "<B")) for i in range(len(case["cities"]))) or "-"
    line = " ".join(map(str, [
        rc.enc_cities(case), units, tiles, rc.enc_words(case), types, quality, vis,
        ";".join(f"{k}={v}" for k, v in env.items()), "->", stop, "+".join(f"{a:x}" for a in trace), rc.enc_frame(o), after,
        sizes, eax if stop == "51b2ba" else "-", "+".join(o.log) or "-"]))
    return line, stop, trace


def main():
    here = Path(__file__).resolve().parent.parent
    ap_ = argparse.ArgumentParser()
    ap_.add_argument("--count", type=int, default=2000)
    ap_.add_argument("--seed", type=int, default=5991)
    ap_.add_argument("--out", default=str(here / "docs/evidence/ai-whole.json"))
    ap_.add_argument("--vectors", default=str(here / "docs/evidence/ai-whole-vectors.txt"))
    args = ap_.parse_args()
    binary = (Path(os.environ["CIVTOT_HOME"]) / "civ2.bak").read_bytes()
    o = Original(binary)
    rng = random.Random(args.seed)
    stops: dict[str, int] = {}
    blocks: dict[int, int] = {}
    slot0 = 0
    lines = []
    for _ in range(args.count):
        case = random_case(rng)
        slot0 += any(u["slot"] == 0 for u in case["units"])
        line, stop, trace = run_case(o, case)
        stops[stop] = stops.get(stop, 0) + 1
        for address in set(trace):
            blocks[address] = blocks.get(address, 0) + 1
        lines.append(line)
    report = {
        "probe": "tools/ai_whole_check.py",
        "entry": hex(ENTRY),
        "stops": stops,
        "count": args.count,
        "seed": args.seed,
        "slot0_cases": slot0,
        "cases_reaching": {hex(a): n for a, n in sorted(blocks.items())},
        "vectors_sha256": hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest(),
    }
    Path(args.out).write_text(json.dumps(report, indent=2) + "\n")
    Path(args.vectors).write_text("\n".join(lines) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k != "vectors_sha256"}))
    print("sha256", report["vectors_sha256"][:16], "…")


if __name__ == "__main__":
    main()
