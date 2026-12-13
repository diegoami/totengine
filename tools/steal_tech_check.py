#!/usr/bin/env python3
"""Original Steal Technology mission (#566): the handler 0x4a5f29 of the Diplomat mission
routine 0x4a53ab(unit, city), with the Spy escape 0x4a46c6 and the pre-check 0x4a4bda it
calls, executed from the unpatched civ2.bak under Unicorn.

The routine runs end to end from its first instruction (as tools/diplomat_check.py does for
the menu and the first two missions): a human's menu pick of mission 2, or the computer's
choice (0x4a59d8). Steal Technology then does the following, all run natively here:

* 0x4a4c7f(thief, victim): a human civ under a treaty bit 0xe with the victim is asked the
  INCIDENT question; any answer but yes ends the mission;
* the technology search: a CRT rand() % 100 start, then up to 100 rows (start + i) % 100 that
  exist (not both prerequisites -2), that the victim knows and the thief does not, accepted
  by 0x4a2111(thief, i) (the loop counter, not the row) and, while 0x55376f holds, by the
  restriction on the human thief and the three advances at 0x5f67a6/ae/b6 and advance 0x20;
* no technology: a computer thief goes back to the dispatch (0 Establish Embassy under a
  treaty bit 0xe, else 3 Industrial Sabotage), a human spends a move and is told NOSTEAL;
* a city already stolen from: the STEALHARD question (a human), then the escape pre-check
  0x4a4bda (mode -1); otherwise a human Spy is asked STEALSPECIFIC (1 opens the technology
  list 0x53b26b, recorded here, not run);
* the defenders: units of role 6 on the city tile each stop the attempt with probability
  20% (40% for a Spy, times 3/2 when veteran) by one rand() % 100;
* the theft 0x49dedf(thief, tech, victim, 0, 0) (recorded), the city flag 0x08 and the escape
  0x4a46c6(unit, mode, victim).

Replaced callees (declared in the report): the menu and message dialogs, the question
0x41b190, 0x411c20 and 0x41f290 (answered from the case), the technology grant 0x49dedf
(recorded), the incident routine 0x4a411a (recorded: a Diplomat's theft and a caught
Spy end in it; not ported), the unit placement 0x569afe (the unit's position is written),
the movement exhaustion 0x56cddc (the spent byte is set to 0xfe), the unit deletions
0x56a8c2/0x56c652 and CRT rand() 0x5b11d0 (answered from the case's draws), the stack
check 0x568860 and the text, picture, sound and network helpers. Run unchanged: 0x49c820,
0x4a2111, 0x55376f, 0x4a4c7f, 0x4a4bda, 0x4a46c6, 0x42fffc/0x435dd0/0x566dad (the nearest
city), 0x5691ed/0x568fdf (the tile's units), 0x4545d2 and 0x43002e. The vectors hold
synthetic numbers only.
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
import diplomat_check as dc  # noqa: E402

UNITS, TYPES, CITIES, CIVS = dc.UNITS, dc.TYPES, dc.CITIES, dc.CIVS
CIV_STRIDE, TREATY = dc.CIV_STRIDE, dc.TREATY
HUMAN_MASK, ACTIVE_CIV, NET_MODE = dc.HUMAN_MASK, dc.ACTIVE_CIV, dc.NET_MODE
BATTLE, DIFFICULTY, ONE_MOVE = dc.BATTLE, dc.DIFFICULTY, dc.ONE_MOVE
UNIT_COUNT, CITY_COUNT = dc.UNIT_COUNT, 0x607668
GAME_FLAGS, CUR_MAP, MAP_W = 0x607638, 0x6762F8, 0x6705A0
APOLLO, MASK_BYTE = 0x607768, 0x60771E
EXEMPT = (0x5F67A6, 0x5F67AE, 0x5F67B6)
ADVANCES, LEADERS, CIV_TECHS = 0x5D0A1C, 0x606F78, 0x58  # tech bytes at civ + 0x58
SENTINEL = dc.SENTINEL
DIPLOMAT, SPY, OTHER6 = dc.DIPLOMAT, dc.SPY, 5
THIEF_SLOT, CITY_SLOT = 0, 3
ESCAPE_STOP = 0x53B26B  # the Spy's technology list: recorded, not run
HANDLERS = dc.HANDLERS
EXHAUSTED = 0xFE
QUESTIONS = {0x41B190: "ask", 0x411C20: "hard", 0x41F290: "specific"}
CDECL = [
    0x40CEF0, 0x41F4B8, 0x40CFC0, 0x48F0F6, 0x48F1DA, 0x409520, 0x48F1FB, 0x4866DC,
    0x486659, 0x486300, 0x45A4B0, 0x426F3E, 0x47A074, 0x40CF90, 0x4F0910, 0x45711A,
    0x42095E, 0x5B11D0, 0x444A61, 0x444A28, 0x56A8C2, 0x56C652, 0x467D19,
    0x490851, 0x4094D0, 0x4094F0, 0x41B190, 0x411C20, 0x41F290, 0x49DEDF, 0x4A411A,
    0x569AFE, 0x56CDDC, 0x568860,
]
THISCALL = {0x557B4B: 4, 0x40CF20: 8, 0x5590E8: 12, 0x5590C4: 4, 0x559254: 12,
            0x558D3B: 8, 0x409580: 4, 0x55822A: 0, 0x4EABED: 4}
WORLDS = 24
WORD_FLAGS = (0, 0x80, 0x8000, 0x8080)


class Original(dc.Original):
    """The diplomat probe's CPU with this probe's stub set."""

    FIRST_STOP = 3  # handlers from this mission on stop the run (later probes lower it)
    THISCALL = THISCALL

    def __init__(self, binary):
        from unicorn import Uc, UC_ARCH_X86, UC_MODE_32, UC_HOOK_CODE
        from unicorn.x86_const import (UC_X86_REG_ESP, UC_X86_REG_EIP, UC_X86_REG_EAX,
                                       UC_X86_REG_EBP, UC_X86_REG_ECX)
        self.sp, self.ip, self.ax, self.bp = (UC_X86_REG_ESP, UC_X86_REG_EIP,
                                              UC_X86_REG_EAX, UC_X86_REG_EBP)
        self.cx_reg = UC_X86_REG_ECX
        cpu = self.cpu = Uc(UC_ARCH_X86, UC_MODE_32)
        cpu.mem_map(0, 0x1000)
        cpu.mem_map(0x400000, 0x400000)
        cpu.mem_map(0x100000, 0x10000)
        pe = struct.unpack_from("<I", binary, 0x3C)[0]
        count = struct.unpack_from("<H", binary, pe + 6)[0]
        optional = struct.unpack_from("<H", binary, pe + 20)[0]
        for i in range(count):
            offset = pe + 24 + optional + 40 * i
            _, address, size, raw = struct.unpack_from("<IIII", binary, offset + 8)
            if size and address < 0x400000:
                cpu.mem_write(0x400000 + address, binary[raw:raw + size])
        self.pristine = bytes(cpu.mem_read(0x400000, 0x400000))
        self.case = None
        for address in CDECL:
            cpu.hook_add(UC_HOOK_CODE, self._stub(address, 0), begin=address, end=address)
        for address, pop in self.THISCALL.items():
            cpu.hook_add(UC_HOOK_CODE, self._stub(address, pop), begin=address, end=address)
        cpu.hook_add(UC_HOOK_CODE, self._dispatch, begin=dc.DISPATCH, end=dc.DISPATCH)
        for case, address in enumerate(HANDLERS[self.FIRST_STOP:], self.FIRST_STOP):
            cpu.hook_add(UC_HOOK_CODE, self._stop(case), begin=address, end=address)
        cpu.hook_add(UC_HOOK_CODE, self._stop(ESCAPE_STOP), begin=ESCAPE_STOP,
                     end=ESCAPE_STOP)

    @property
    def cx(self):
        return self.cx_reg

    def _stub(self, address, pop):
        def hook(cpu, _address, _size, _):
            esp = cpu.reg_read(self.sp)
            args = struct.unpack("<6i", cpu.mem_read(esp + 4, 24))
            c = self.case
            result = 0
            if address == 0x557B4B:
                cpu.mem_write(cpu.reg_read(self.cx), bytes(0x600))
            elif address == 0x559254:
                self.items.append(args[1])
            elif address == 0x558D3B:
                self.greyed.append(args[0])
            elif address == 0x409580:
                result = c["pick"] if c["pick"] in self.items else -1
            elif address == 0x5B11D0:
                result = c["draws"][self.draws_used % len(c["draws"])]
                self.draws_used += 1
            elif address == 0x444A61:
                result = int(args[1] == 0x18 and c["marco"])
            elif address == 0x444A28:
                result = c["manhattan"] if args[0] == 0x17 else -1
            elif address == 0x426F3E:
                self.calls.append(f"report:{args[0]}:{args[1]}")
            elif address == 0x4EABED:
                self.calls.append(f"window:{args[0]}")
            elif address == 0x40CF90:
                self.calls.append(f"box:{self._string(args[0])}")
            elif address == 0x4F0910:
                self.calls.append(f"net:{args[0]:#x}")
            elif address in (0x56A8C2, 0x56C652):
                self.calls.append(f"delete:{args[0]}")
            elif address in QUESTIONS:
                key = QUESTIONS[address]
                self.calls.append(f"{key}:{self._string(args[0])}")
                result = c[key]
            elif address == 0x49DEDF:
                self.calls.append("grant:" + ":".join(str(a) for a in args[:5]))
            elif address == 0x4A411A:
                self.calls.append(f"incident:{args[0]}:{args[1]}")
            elif address == 0x569AFE:
                self.calls.append(f"place:{args[0]}:{args[1]}:{args[2]}")
                self.w(UNITS + 40 * args[0], args[1], "<h")
                self.w(UNITS + 40 * args[0] + 2, args[2], "<h")
            elif address == 0x56CDDC:
                self.calls.append(f"exhaust:{args[0]}")
                self.w(UNITS + 40 * args[0] + 0x0A, EXHAUSTED, "<B")
            elif address == 0x568860:
                result = 1
            elif address == 0x486659:
                result = 0
            elif address in (0x40CFC0, 0x47A074, 0x42095E):
                result = 0x700000
            cpu.reg_write(self.ax, result & 0xFFFFFFFF)
            ret = struct.unpack("<I", cpu.mem_read(esp, 4))[0]
            cpu.reg_write(self.sp, esp + 4 + pop)
            cpu.reg_write(self.ip, ret)
        return hook

    def _stop(self, case):
        def hook(cpu, _address, _size, _):
            self.stopped = case
            cpu.emu_stop()
        return hook

    def call(self, routine, *args):
        self.items, self.greyed, self.calls, self.dispatched = [], [], [], []
        self.stopped, self.draws_used = None, 0
        frame = struct.pack("<I", SENTINEL) + b"".join(struct.pack("<i", a) for a in args)
        self.cpu.mem_write(0x10F000, frame)
        self.cpu.reg_write(self.sp, 0x10F000)
        self.cpu.emu_start(routine, SENTINEL, count=3_000_000)
        assert self.stopped is not None or self.cpu.reg_read(self.ip) == SENTINEL, \
            f"{routine:#x} did not return"


def make_world(rng):
    """The Rules-derived tables: which advances exist, their groups, the leaders' flags."""
    exists = [1] * 100
    for i in range(100):
        if rng.random() < 0.12:
            exists[i] = 0
    group = [rng.choice((-1, -1, 0, 1, 2, 3, 4, 5, 6, 7)) for _ in range(100)]
    leaders = []
    for _ in range(4):
        leaders.append("".join(rng.choice("0000011222") for _ in range(8)))
    return {"exists": exists, "group": group, "leaders": leaders}


def random_techs(rng, density):
    """100 advances as a 13-byte mask: bit n of byte n // 8."""
    mask = bytearray(13)
    for n in range(100):
        if rng.random() < density:
            mask[n // 8] |= 1 << (n % 8)
    return bytes(mask)


def random_case(rng, worlds):
    civ = rng.randint(1, 7)
    owner = rng.choice([o for o in range(8) if o != civ and (o or rng.random() < 0.06)])
    human = rng.randint(0, 255)
    human = human | (1 << civ) if rng.random() < 0.75 else human & ~(1 << civ)
    active = civ if rng.random() < 0.85 else rng.randint(0, 7)
    victim_density = rng.choice((0.1, 0.4, 0.7, 0.95))
    thief_density = rng.choice((0.05, 0.3, 0.6, 0.9))
    types = []
    for _ in range(rng.choice((0, 0, 1, 1, 2, 3))):
        types.append((rng.choice((1, 2, DIPLOMAT, DIPLOMAT, SPY, SPY, OTHER6)),
                      int(rng.random() < 0.3)))
    order = list(range(len(types)))
    rng.shuffle(order)
    treaty = 0
    for bit in (0x1, 0x2, 0x4, 0x8, 0x10, 0x80, 0x2000):
        if rng.random() < 0.2:
            treaty |= bit
    flags = 0
    for bit in (0x08, 0x20000, 0x01, 0x80):
        if rng.random() < (0.35 if bit == 0x08 else 0.2):
            flags |= bit
    thief_techs = random_techs(rng, thief_density)
    victim_techs = random_techs(rng, victim_density)
    # The byte at 0x60771e holds the civs that know advance 76 (Space Flight): the thief's
    # and the victim's bits follow their techs, the others are free.
    space = rng.randint(0, 255) & ~((1 << civ) | (1 << owner))
    space |= ((thief_techs[9] >> 4) & 1) << civ
    if owner:
        space |= ((victim_techs[9] >> 4) & 1) << owner
    candidate_hint = rng.randint(0, 99)
    exempt = [rng.choice((-1, rng.randint(0, 99), candidate_hint)) for _ in range(3)]
    return {
        "civ": civ, "owner": owner, "human": human & 0xFF, "active": active,
        "battle": 0, "type": rng.choice((DIPLOMAT, DIPLOMAT, SPY, SPY, SPY, OTHER6)),
        "veteran": int(rng.random() < 0.3), "spent": rng.randint(0, 5),
        "treaty": treaty,
        "back": sum(b for b in (0x1, 0x2, 0x4, 0x8, 0x10, 0x80) if rng.random() < 0.2),
        "marco": rng.random() < 0.1, "manhattan": rng.choice((-1, -1, 4)),
        "difficulty": rng.randint(0, 5), "net": rng.choice((0, 0, 3, 4)),
        "owner_word": rng.randint(0, 9), "owner_gov": rng.randint(0, 7),
        "game_word": rng.choice(WORD_FLAGS), "apollo": rng.choice((-1, -1, -2, 7)),
        "mask_byte": space, "exempt": exempt,
        "world": rng.randrange(len(worlds)), "leader": rng.randrange(4),
        "thief_techs": thief_techs, "victim_techs": victim_techs,
        "flags": flags, "size": rng.choice((1, 2, 3, 6, 12)), "palace": rng.random() < 0.1,
        "defenders": types, "chain": order,
        "own_cities": [(rng.randrange(0, 30, 2) + rng.randrange(2) * 0, rng.randrange(0, 20))
                       for _ in range(rng.choice((0, 1, 1, 2, 3)))],
        "flat": rng.random() < 0.3, "width": rng.choice((40, 50, 60)),
        "draws": [rng.randint(0, 0x7FFF) for _ in range(10)],
        "pick": rng.choice((2, 2, 2, 2, 2, 0, 1)),
        "ask": rng.choice((0, 1, 1)), "hard": rng.choice((0, 1, 1)),
        "specific": rng.choice((-1, 0, 0, 0, 1)),
        "barb_option": rng.choice((0, 1)),
    }


def setup(o, case, worlds):
    o.reset()
    w = worlds[case["world"]]
    o.w(BATTLE, case["battle"], "<h")
    o.w(HUMAN_MASK, case["human"], "<B")
    o.w(ACTIVE_CIV, case["active"], "<i")
    o.w(NET_MODE, case["net"], "<B")
    o.w(DIFFICULTY, case["difficulty"], "<B")
    o.w(dc.BARB_OPTION, case["barb_option"], "<B")
    o.w(ONE_MOVE, 3, "<B")
    o.w(CUR_MAP, 0, "<i")
    o.w(MAP_W, case["width"], "<h")
    o.w(GAME_FLAGS, case["game_word"] | (0x8000 if case["flat"] else 0), "<H")
    o.w(APOLLO, case["apollo"], "<h")
    o.w(MASK_BYTE, case["mask_byte"], "<B")
    for address, value in zip(EXEMPT, case["exempt"]):
        o.w(address, value, "<b")
    for a in range(8):
        for b in range(8):
            o.w(TREATY + a * CIV_STRIDE + 4 * b, 0, "<I")
    civ, owner = case["civ"], case["owner"]
    o.w(TREATY + civ * CIV_STRIDE + 4 * owner, case["treaty"], "<I")
    o.w(TREATY + owner * CIV_STRIDE + 4 * civ, case["back"], "<I")
    o.w(CIVS + owner * CIV_STRIDE + 0x1C, case["owner_word"], "<h")
    o.w(CIVS + owner * CIV_STRIDE + 0x15, case["owner_gov"], "<B")
    o.w(CIVS + civ * CIV_STRIDE + 6, case["leader"], "<h")
    o.cpu.mem_write(CIVS + civ * CIV_STRIDE + CIV_TECHS, case["thief_techs"])
    if owner:
        o.cpu.mem_write(CIVS + owner * CIV_STRIDE + CIV_TECHS, case["victim_techs"])
    for row in range(100):
        base = ADVANCES + 20 * row
        o.w(base, w["group"][row], "<i")
        gone = not w["exists"][row]
        o.w(base + 0x0E, -2 if gone else -1, "<b")
        o.w(base + 0x0F, -2 if gone else -1, "<b")
    for leader, flags in enumerate(w["leaders"]):
        o.cpu.mem_write(LEADERS + 60 * leader, bytes(int(ch) for ch in flags))
    for t in (1, 2, DIPLOMAT, SPY, OTHER6):
        o.cpu.mem_write(TYPES + 40 * t, bytes(40))
        o.w(TYPES + 40 * t + 0x12, 6 if t in (DIPLOMAT, SPY, OTHER6) else 1, "<b")
    for t in (1, 2, 3):
        o.w(TYPES + 40 * t + 0x18, -1 if t == 2 else 0, "<i")
    o.cpu.mem_write(UNITS, bytes(40 * 8))
    unit = bytearray(40)
    struct.pack_into("<hhh", unit, 0, 10, 10, 0)
    unit[8], unit[9], unit[0x0A] = case["type"], civ, case["spent"]
    struct.pack_into("<h", unit, 6, 0x2000 if case["veteran"] else 0)
    struct.pack_into("<hh", unit, 0x1A, -1, -1)
    struct.pack_into("<I", unit, 0x1E, 101)
    o.cpu.mem_write(UNITS + 40 * THIEF_SLOT, bytes(unit))
    slots = [1 + i for i in range(len(case["defenders"]))]
    chain = [slots[i] for i in case["chain"]]
    for i, (t, vet) in enumerate(case["defenders"]):
        rec = bytearray(40)
        struct.pack_into("<hhh", rec, 0, 12, 10, 0)
        rec[8], rec[9] = t, owner
        struct.pack_into("<h", rec, 6, 0x2000 if vet else 0)
        place = chain.index(slots[i])
        prev = chain[place - 1] if place else -1
        nxt = chain[place + 1] if place + 1 < len(chain) else -1
        struct.pack_into("<hh", rec, 0x1A, prev, nxt)
        struct.pack_into("<I", rec, 0x1E, 200 + slots[i])
        o.cpu.mem_write(UNITS + 40 * slots[i], bytes(rec))
    o.w(UNIT_COUNT, 1 + len(case["defenders"]), "<h")
    # City slot 3 is the target; slots 4.. are the thief civ's own cities.
    o.cpu.mem_write(CITIES, bytes(92 * 12))
    rec = bytearray(92)
    struct.pack_into("<hhh", rec, 0, 12, 10, 0)
    struct.pack_into("<I", rec, 6, case["flags"])
    rec[0x0A], rec[0x0B] = owner, case["size"]
    struct.pack_into("<I", rec, 0x56, 1000 + CITY_SLOT)
    if case["palace"]:
        rec[0x36] |= 1 << 1
    o.cpu.mem_write(CITIES + 92 * CITY_SLOT, bytes(rec))
    for k, (x, y) in enumerate(case["own_cities"]):
        slot = CITY_SLOT + 1 + k
        own = bytearray(92)
        struct.pack_into("<hhh", own, 0, x, y, 0)
        own[0x0A], own[0x0B] = civ, 3
        struct.pack_into("<I", own, 0x56, 1000 + slot)
        o.cpu.mem_write(CITIES + 92 * slot, bytes(own))
    o.w(CITY_COUNT, CITY_SLOT + 1 + len(case["own_cities"]), "<h")


def run_case(o, case, worlds):
    setup(o, case, worlds)
    o.case = case
    o.call(dc.MISSION, THIEF_SLOT, CITY_SLOT)
    civ, owner = case["civ"], case["owner"]
    base = UNITS + 40 * THIEF_SLOT
    return {
        "items": list(o.items), "dispatched": list(o.dispatched), "stopped": o.stopped,
        "calls": list(o.calls), "draws": o.draws_used,
        "treaty": o.r(TREATY + civ * CIV_STRIDE + 4 * owner, "<I"),
        "back": o.r(TREATY + owner * CIV_STRIDE + 4 * civ, "<I"),
        "spent": o.r(base + 0x0A, "<B"), "x": o.r(base, "<h"), "y": o.r(base + 2, "<h"),
        "word": o.r(base + 6, "<H"),
        "flags": o.r(CITIES + 92 * CITY_SLOT + 6, "<I"),
    }


def joined(values):
    return "+".join(str(v) for v in values) or "-"


def encode(case, result, worlds):
    units = joined(f"{t}:{v}" for t, v in case["defenders"])
    chain = joined(case["chain"])
    own = joined(f"{x}:{y}" for x, y in case["own_cities"])
    calls = joined(result["calls"]).replace(" ", "_")
    return (
        f"{case['civ']} {case['owner']} {case['human']} {case['active']} {case['type']} "
        f"{case['veteran']} {case['spent']} {case['treaty']:x} {case['back']:x} "
        f"{int(case['marco'])} {case['manhattan']} {case['difficulty']} {case['net']} "
        f"{case['owner_word']} {case['owner_gov']} {case['game_word']:x} {case['apollo']} "
        f"{case['mask_byte']} {joined(case['exempt'])} {case['world']} {case['leader']} "
        f"{case['thief_techs'].hex()} {case['victim_techs'].hex()} {case['flags']:x} "
        f"{case['size']} {int(case['palace'])} {units} {chain} {own} "
        f"{int(case['flat'])} {case['width']} {joined(case['draws'])} {case['pick']} "
        f"{case['ask']} {case['hard']} {case['specific']} {case['barb_option']} -> "
        f"{joined(result['items'])} {joined(result['dispatched'])} "
        f"{result['stopped'] if result['stopped'] is not None else '-'} {result['draws']} "
        f"{result['treaty']:x} {result['back']:x} {result['spent']} {result['x']} "
        f"{result['y']} {result['word']:x} {result['flags']:x} {calls}"
    )


HEADER = (
    "# civ owner human active type veteran spent treaty(hex) back(hex) marco manhattan "
    "difficulty net owner_word owner_gov game_word(hex) apollo mask_byte exempt(3) world "
    "leader thief_techs victim_techs city_flags(hex) size palace defenders(type:veteran) "
    "chain(order of the defenders) own_cities(x:y) flat width draws pick ask hard specific "
    "barb_option -> items dispatched stopped draws_used treaty back spent x y unit_word(hex) "
    "city_flags(hex) calls"
)


def world_line(index, world):
    exists = "".join(str(v) for v in world["exists"])
    group = ",".join(str(v) for v in world["group"])
    return f"# world {index} {exists} {group} {','.join(world['leaders'])}"


def run(binary, count, seed=5662):
    o = Original(binary)
    rng = random.Random(seed)
    worlds = [make_world(rng) for _ in range(WORLDS)]
    lines = [HEADER] + [world_line(i, w) for i, w in enumerate(worlds)]
    summary = {"cases": count, "human": 0, "computer": 0, "stolen": 0, "no_technology": 0,
               "redirected": 0, "foiled": 0, "escaped": 0, "lost": 0, "asked": 0,
               "refused": 0, "specific": 0, "other_mission": 0, "restricted": 0}
    for _ in range(count):
        case = random_case(rng, worlds)
        result = run_case(o, case, worlds)
        calls = result["calls"]
        d = result["dispatched"]
        if result["items"]:
            summary["human"] += 1
        else:
            summary["computer"] += 1
        if any(c.startswith("grant:") for c in calls):
            summary["stolen"] += 1
        if any(c == "box:NOSTEAL" for c in calls):
            summary["no_technology"] += 1
        if len(d) > 1 and d[0] == 2 and d[-1] != 2:
            summary["redirected"] += 1
        if any(c.startswith("curses") or c == "box:CURSES" for c in calls):
            summary["foiled"] += 1
        if any(c.startswith("place:") for c in calls):
            summary["escaped"] += 1
        if any(c.startswith("incident:") for c in calls):
            summary["lost"] += 1
        if any(c.startswith("ask:") for c in calls):
            summary["asked"] += 1
        if result["stopped"] == ESCAPE_STOP:
            summary["specific"] += 1
        elif result["stopped"] is not None:
            summary["other_mission"] += 1
        if case["game_word"] & 0x80:
            summary["restricted"] += 1
        lines.append(encode(case, result, worlds))
    return lines, summary


def main():
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--home", default=os.environ.get("CIVTOT_HOME"))
    p.add_argument("--count", type=int, default=2000)
    p.add_argument("--report", type=Path)
    p.add_argument("--vectors", type=Path)
    a = p.parse_args()
    if not a.home:
        p.error("set CIVTOT_HOME or pass --home")
    binary = (Path(a.home) / "civ2.bak").read_bytes()
    lines, summary = run(binary, a.count)
    text = "\n".join(lines) + "\n"
    report = {
        "source": "civ2.bak",
        "source_sha256": hashlib.sha256(binary).hexdigest(),
        "routine": "0x4a5f29 (Steal Technology) inside 0x4a53ab, with 0x4a46c6/0x4a4bda",
        "executed_unchanged": ["0x49c820", "0x4a2111", "0x55376f", "0x4a4c7f", "0x4a4bda",
                               "0x4a46c6", "0x42fffc/0x435dd0/0x566dad", "0x5691ed/0x568fdf",
                               "0x4545d2", "0x43002e", "0x4a5bc7", "0x4a5d7c"],
        "replaced": {
            "0x41b190/0x411c20/0x41f290": "the INCIDENT, STEALHARD and STEALSPECIFIC "
                                          "questions, answered from the case",
            "0x49dedf": "the technology grant (recorded: thief, technology, victim)",
            "0x4a411a": "the incident routine (recorded, not ported)",
            "0x569afe/0x56cddc": "unit placement (position written) and movement "
                                 "exhaustion (spent byte 0xfe)",
            "0x56a8c2/0x56c652": "unit deletion (recorded)",
            "0x5b11d0": "CRT rand() answered from the case's draws",
            "0x53b26b": "the Spy's technology list (the run stops there)",
            "other": "dialog objects, text, picture, sound and network helpers (UI)",
        },
        "summary": summary,
        "vectors_sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    if a.vectors:
        a.vectors.write_text(text)
    if a.report:
        a.report.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(summary))


if __name__ == "__main__":
    main()
